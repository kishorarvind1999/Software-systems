#![no_std]
#![no_main]

extern crate cortex_m_rt as rt;
extern crate tudelft_lm3s6965_pac as _;

use crate::drawing::font::LETTERS;
use crate::uart::Uart;
use crate::uart::{Message, State};
use core::arch::asm;
use core::fmt::Write;
use cortex_m_semihosting::{hprint, hprintln};
use drawing::brightness::Brightness;
use drawing::screen::Screen;
use rt::entry;
use serde::{Deserialize, Serialize};
use tudelft_lm3s6965_pac::Peripherals;

mod drawing;
mod exceptions;
mod uart;

mod mutex;

#[entry]
fn main() -> ! {
    // hprintln is kind of like cheating. On real hardware this is (usually)
    // not possible, but because we are running inside an emulator, we can
    // actually talk to the emulator and print to the stdout fo the emulator.
    // This is useful for debugging, but again: it doesn't work on real hardware.
    hprintln!("Embedded code started");
    let mut dp = Peripherals::take().unwrap();

    // initialize the screen for drawing
    let mut screen = Screen::new(&mut dp.SSI0, &mut dp.GPIO_PORTC);
    screen.reset();

    // initialize the UART.
    let mut uart = Uart::new(dp.UART0);

    // and write something to be received by the runner
    //writeln!(&mut uart, "Hello, World!").unwrap();

    // while true, see if we received new bytes (you should make it so
    // uart receives trigger an interrupt which push to some kind of
    // buffer so this read operation works)
    loop {
        while let Some(i) = uart.read() {
            hprintln!("Received: {:?}", i);
            match i {
                Message::UpdateLocation { dx, dy } => screen.change_pos(dx, dy),
                Message::RecordStep => screen.increment_steps(),
                Message::ChangePage => screen.change_page(),
                Message::QuerySteps => writeln!(&mut uart, "{}", screen.steps).unwrap(),
                Message::ResetState => screen.reset(),
                Message::Help => {}
                _ => hprintln!("Invalid message"),
            }
        }

        // SAFETY:
        // 1. `asm!("wfi")` is a low-level assembly instruction that puts the CPU to sleep until an interrupt occurs.
        // 2. This is safe because the system is configured to wake up on UART interrupts, which are properly managed.
        // 3. The CPU will not remain indefinitely halted as long as interrupts are correctly enabled and handled.
        unsafe { asm!("wfi") }
    }
}
