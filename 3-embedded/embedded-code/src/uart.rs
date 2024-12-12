use core::fmt::Write;
use tudelft_lm3s6965_pac::interrupt;
use tudelft_lm3s6965_pac::UART0;

pub struct Uart {
    uart: UART0
}

impl Uart {
    pub fn new(uart: UART0) -> Self {
        // Configure UART0: Enable, set baud rate, enable FIFOs, etc.
        uart.ctl.modify(|_, w| w.uart_ctl_uarten().clear_bit()); // Disable UART for configuration

        // Set baud rate (example: 115200 baud with 16 MHz clock)
        uart.ibrd.write(|w| unsafe { w.uart_ibrd_divint().bits(8) }); // Integer part of the divisor
        uart.fbrd.write(|w| unsafe { w.uart_fbrd_divfrac().bits(44) }); // Fractional part of the divisor

        // Configure line control: 8N1 (8 data bits, no parity, 1 stop bit)
        uart.lcrh.write(|w| w.uart_lcrh_fen().set_bit());

        // Enable UART, TX, and RX
        uart.ctl.modify(|_, w| w.uart_ctl_uarten().set_bit().uart_ctl_rxe().set_bit().uart_ctl_txe().set_bit());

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
    todo!()
}
