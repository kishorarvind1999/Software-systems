use crate::drawing::font::S;
use crate::mutex::Mutex;
use core::fmt::Write;
use cortex_m_semihosting::hprintln;
use postcard::from_bytes;
use serde::{Deserialize, Serialize};
use tudelft_lm3s6965_pac::interrupt;
use tudelft_lm3s6965_pac::UART0;

const BUFFER_SIZE: usize = 1024;

pub(crate) struct State {
    dx: f32,
    dy: f32,
    steps: u32,
}

impl State {
    fn new() -> Self {
        Self {
            dx: 0.0,
            dy: 0.0,
            steps: 0,
        }
    }
    fn update_location(&mut self, dx: f32, dy: f32) {
        self.dx += dx;
        self.dy += dy;
    }

    fn record_step(&mut self) {
        self.steps += 1;
    }

    fn reset(&mut self) {
        self.dx = 0.0;
        self.dy = 0.0;
        self.steps = 0;
    }
}

#[derive(Serialize, Deserialize, Clone)]
struct MessageWithChecksum {
    message: Message,
    checksum: u8,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum Message {
    UpdateLocation { dx: u8, dy: u8 },
    RecordStep,
    ChangePage,
    QuerySteps,
    ResetState,
    Help,
}

fn calculate_checksum(data: &[u8]) -> u8 {
    data.iter().fold(0, |acc, &x| acc.wrapping_add(x))
}

fn verify_checksum(data: &[u8], checksum: u8) -> bool {
    hprintln!("Expected checksum: {}", checksum);
    hprintln!("Calculated checksum: {}", calculate_checksum(data));
    calculate_checksum(data) == checksum
}

// SAFETY:
// 1. `RX_BUFFER`, READ_IDX and `WRITE_IDX` are `static mut` variables that require `unsafe` for initialization.
// 2. The initialization is performed exactly once during program startup, ensuring no race conditions.
// 3. Access to these statics is synchronized through the `Mutex` implementation, which ensures safe, exclusive access.
static mut RX_BUFFER: Option<Mutex<[u8; BUFFER_SIZE]>> = None;
static mut WRITE_IDX: Option<Mutex<usize>> = None;
static mut READ_IDX: Option<Mutex<usize>> = None;

fn initialize_statics() {
    unsafe {
        RX_BUFFER = Some(Mutex::new([0; BUFFER_SIZE]));
        WRITE_IDX = Some(Mutex::new(0));
        READ_IDX = Some(Mutex::new(0));
    }
}

pub struct Uart {
    uart: UART0,
}

impl Uart {
    pub fn new(uart: UART0) -> Self {
        initialize_statics();

        // Configure UART0: Enable, set baud rate, enable FIFOs, etc.
        uart.ctl.modify(|_, w| w.uart_ctl_uarten().clear_bit()); // Disable UART for configuration

        // Set baud rate (example: 115200 baud with 16 MHz clock)
        uart.ibrd.write(|w| unsafe { w.uart_ibrd_divint().bits(8) }); // Integer part of the divisor
        uart.fbrd
            .write(|w| unsafe { w.uart_fbrd_divfrac().bits(44) }); // Fractional part of the divisor

        // Configure line control: 8N1 (8 data bits, no parity, 1 stop bit)
        uart.lcrh.write(|w| w.uart_lcrh_fen().set_bit());

        // Enable UART, TX, and RX
        uart.ctl.modify(|_, w| {
            w.uart_ctl_uarten()
                .set_bit()
                .uart_ctl_rxe()
                .set_bit()
                .uart_ctl_txe()
                .set_bit()
        });
        uart.im.write(|w| w.uart_im_rxim().set_bit());

        // SAFETY:
        // 1. `NVIC::unmask` enables the UART0 interrupt in the NVIC.
        // 2. This is safe because the corresponding interrupt handler is implemented and manages UART communication safely.
        // 3. The UART peripheral and interrupt configuration are valid and follow the Cortex-M hardware specification.
        unsafe {
            cortex_m::peripheral::NVIC::unmask(tudelft_lm3s6965_pac::Interrupt::UART0);
        }

        Self { uart }
    }

    pub fn send_message(&mut self, message: &Message) {
        let mut buffer = [0u8; BUFFER_SIZE];
        if let Ok(serialized) = postcard::to_slice(&message, &mut buffer) {
            let checksum = calculate_checksum(serialized);
            let wrapped = MessageWithChecksum {
                message: message.clone(),
                checksum,
            };

            if let Ok(wrapped_serialized) = postcard::to_slice(&wrapped, &mut buffer) {
                for byte in wrapped_serialized.iter().copied() {
                    while self.uart.fr.read().uart_fr_txff().bit_is_set() {}
                    self.uart.dr.write(|w| unsafe { w.bits(byte.into()) });
                }
            }
        }
    }

    pub fn read(&mut self) -> Option<Message> {
        let mut result = None;
        unsafe {
            if let (Some(rx_buffer), Some(write_idx), Some(read_idx)) =
                (&RX_BUFFER, &WRITE_IDX, &READ_IDX)
            {
                rx_buffer.update(|buffer| {
                    read_idx.update(|idx| {
                        if *idx != 0 {
                            if let Ok(wrapped) =
                                from_bytes::<MessageWithChecksum>(&buffer[..*idx - 1])
                            {
                                result = Some(wrapped.message);
                            }
                            *idx = 0;
                        }
                    })
                });
            }
        }
        result
    }

    // pub fn read(&mut self) -> Option<Message> {
    //     hprintln!("Read has been called");
    //     let mut result = None;
    //     unsafe {
    //         if let (Some(rx_buffer), Some(write_idx)) = (&RX_BUFFER, &WRITE_IDX) {
    //             rx_buffer.update(|buffer| {
    //                 write_idx.update(|idx| {
    //                     while !self.uart.fr.read().uart_fr_rxfe().bit_is_set() {
    //                         let received_byte = self.uart.dr.read().bits() as u8;
    //
    //                         if *idx < BUFFER_SIZE {
    //                             buffer[*idx] = received_byte;
    //                             *idx += 1;
    //
    //                             if received_byte == b'\n' {
    //                                 if let Ok(wrapped) =
    //                                     from_bytes::<MessageWithChecksum>(&buffer[..*idx - 1])
    //                                 {
    //                                     if verify_checksum(&buffer[..*idx - 1], wrapped.checksum) {
    //                                         hprintln!("Checksum verified, message: {:?}", wrapped.message);
    //                                         result = Some(wrapped.message);
    //                                     } else {
    //                                         hprintln!("Checksum mismatch, message ignored");
    //                                     }
    //                                 } else {
    //                                     hprintln!("Deserialization failed, message ignored");
    //                                 }
    //                                 *idx = 0;
    //                             }
    //                         } else {
    //                             hprintln!("Buffer overflow, clearing buffer");
    //                             *idx = 0;
    //                         }
    //                     }
    //                 })
    //             });
    //         }
    //     }
    //     result
    // }
}

impl Write for Uart {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        for &byte in s.as_bytes() {
            while self.uart.fr.read().uart_fr_txff().bit_is_set() {}
            self.uart.dr.write(|w| unsafe { w.bits(byte.into()) });
        }
        Ok(())
    }
}

// SAFETY: 
// 1. Initializing `static mut RX_BUFFER` and `WRITE_IDX` is safe because it happens exactly once during initialization.
// 2. Access to these statics is synchronized using `Mutex`, ensuring no data races.
// 3. `UART0::ptr()` returns a raw pointer to the UART hardware registers, which is safe to dereference 
//    because the access is managed by the hardware and interrupt handler.
#[interrupt]
unsafe fn UART0() {
    let uart = &*UART0::ptr();
    hprintln!("Interrupt has been triggered");

    if let (Some(rx_buffer), Some(write_idx), Some(read_idx)) = (&RX_BUFFER, &WRITE_IDX, &READ_IDX)
    {
        rx_buffer.update(|buffer| {
            write_idx.update(|idx| {
                while !uart.fr.read().uart_fr_rxfe().bit_is_set() {
                    let received_byte = uart.dr.read().bits() as u8;

                    if *idx < BUFFER_SIZE {
                        buffer[*idx] = received_byte;
                        *idx += 1;

                        if received_byte == b'\n' {
                            hprintln!("Received bytes: {:?}", &buffer[..*idx - 1]);
                            if let Ok(wrapped) =
                                from_bytes::<MessageWithChecksum>(&buffer[..*idx - 1])
                            {
                                if verify_checksum(&buffer[..*idx - 2], wrapped.checksum) {
                                    hprintln!("Checksum verified, message: {:?}", wrapped.message);
                                    read_idx.update(|r_idx| *r_idx = *idx);
                                } else {
                                    hprintln!(
                                        "Checksum mismatch, message ignored: {:?}",
                                        wrapped.message
                                    );
                                }
                            } else {
                                hprintln!("Deserialization failed, message ignored");
                            }
                            *idx = 0;
                        }
                    } else {
                        hprintln!("Buffer overflow, clearing buffer");
                        *idx = 0;
                    }
                }
            })
        });
    }

    uart.icr.write(|w| w.uart_icr_rxic().set_bit());
}
