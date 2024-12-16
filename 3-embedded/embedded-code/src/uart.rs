use crate::mutex::Mutex;
use core::fmt::Write;
use cortex_m_semihosting::hprintln;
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

#[derive(Serialize, Deserialize)]
struct MessageWithChecksum {
    message: Message,
    checksum: u8,
}

#[derive(Serialize, Deserialize)]
enum Message {
    UpdateLocation { dx: f32, dy: f32 },
    RecordStep,
    ChangePage { page: u8 },
    QuerySteps,
    ResetState,
    Help,
}

pub struct Uart {
    uart: UART0,
}

impl Uart {
    pub fn new(uart: UART0) -> Self {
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

        unsafe {
            cortex_m::peripheral::NVIC::unmask(tudelft_lm3s6965_pac::Interrupt::UART0);
        }

        Self { uart }
    }

    pub fn write(&mut self, value: &[u8]) {
        for &byte in value {
            // Wait for space in the transmit FIFO
            while self.uart.fr.read().uart_fr_txff().bit_is_set() {}
            // Write the byte to the data register
            self.uart.dr.write(|w| unsafe { w.bits(byte.into()) });
        }
    }

    pub fn read(&mut self) -> Option<u8> {
        // Check if the receive FIFO is empty
        if self.uart.fr.read().uart_fr_rxfe().bit_is_set() {
            None // No data available
        } else {
            // Read the byte from the data register
            Some(self.uart.dr.read().bits() as u8)
        }
    }
}

impl Write for Uart {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        self.write(s.as_bytes());
        Ok(())
    }
}

#[interrupt]
unsafe fn UART0() {
    let uart = &*UART0::ptr();
    hprintln!("Interrupt has been triggered");

    static mut RX_BUFFER: [u8; BUFFER_SIZE] = [0; BUFFER_SIZE];
    static mut WRITE_IDX: usize = 0;

    while !uart.fr.read().uart_fr_rxfe().bit_is_set() {
        let received_byte = uart.dr.read().bits() as u8;

        if WRITE_IDX < RX_BUFFER.len() {
            RX_BUFFER[WRITE_IDX] = received_byte;
            WRITE_IDX += 1;

            if received_byte == b'\n' {
                if let Ok(message) = core::str::from_utf8(&RX_BUFFER[..WRITE_IDX - 1]) {
                    hprintln!("Received message: {}", message);
                } else {
                    hprintln!("Invalid UTF-8 message");
                }
                WRITE_IDX = 0;
            }
        } else {
            hprintln!("Buffer overflow, clearing buffer");
            WRITE_IDX = 0;
        }
    }


    uart.icr.write(|w| w.uart_icr_rxic().set_bit());
}

/*
#[interrupt]
unsafe fn UART0() {
    let uart = &*UART0::ptr();

    while !uart.fr.read().uart_fr_rxfe().bit_is_set() {
        let received_byte = uart.dr.data().read()..bits();

        BUFFER.update(|buf| {
            buf[WRITE_IDX] = received_byte;
            WRITE_IDX = (WRITE_IDX + 1) % buf.len();
        });
    }

    if let Some(message) = parse_message() {
        process_message(message);
    }

    uart.icr.write(|w| w.uart_icr_rxic().set_bit());
}

fn calculate_checksum(data: &[u8]) -> u8 {
    data.iter().fold(0, |acc, &x| acc.wrapping_add(x))
}

fn verify_checksum(data: &[u8], checksum: u8) -> bool {
    calculate_checksum(data) == checksum
}

fn parse_message() -> Option<crate::uart::Message> {
    crate::uart::BUFFER.update(|buf| {
        let data = &buf[crate::uart::READ_IDX..crate::uart::WRITE_IDX];
        if let Ok(parsed) = serde_json::from_slice::<crate::uart::MessageWithChecksum>(data) {
            if verify_checksum(data, parsed.checksum) {
                Some(parsed.message)
            } else {
                None
            }
        } else {
            None
        }
    })
}

fn process_message(message: Message) {
    match message {
        Message::UpdateLocation { dx, dy } => STATE.update(|state| state.update_location(dx, dy)),
        Message::RecordStep => STATE.update(|state| state.record_step()),
        Message::ChangePage { page } => change_page(page),
        Message::QuerySteps => query_steps(),
        Message::ResetState => STATE.update(|state| state.reset()),
        Message::Help => display_help(),
    }
}

fn change_page(page: u8) {
    match page {
        0 => hprintln!("Switched to Map View").unwrap(),
        1 => hprintln!("Switched to Counter View").unwrap(),
        _ => hprintln!("Unknown Page: {}").unwrap(),
    }
}

fn query_steps() {
    let steps = STATE.update(|state| state.steps);
    hprintln!("Total Steps: {}", steps).unwrap();
}

fn display_help() {
    hprintln!("Available Commands:").unwrap();
    hprintln!("1. UpdateLocation {{ dx: f32, dy: f32 }} - Simulate a step and movement.").unwrap();
    hprintln!("2. RecordStep - Increment the step count.").unwrap();
    hprintln!("3. ChangePage {{ page: u8 }} - Switch views: 0 for Map View, 1 for Counter View.").unwrap();
    hprintln!("4. QuerySteps - Get the total number of steps recorded.").unwrap();
    hprintln!("5. ResetState - Reset the state to initial values.").unwrap();
    hprintln!("6. Help - Display this help page.").unwrap();
}

 */
