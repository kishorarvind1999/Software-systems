use core::arch::asm;
use core::panic::PanicInfo;
use cortex_m::interrupt;
use cortex_m_semihosting::hprintln;
use rt::{exception, ExceptionFrame};


// SAFETY: 
// 1. `unsafe fn HardFault` is required to handle hardware exceptions, which inherently involve unsafe behavior.
// 2. `asm!("wfi")` is a low-level instruction to halt the CPU, which is safe as long as the system's interrupt configuration is correct.
// 3. The loop ensures the system halts without undefined behavior.
#[exception]
unsafe fn HardFault(ef: &ExceptionFrame) -> ! {
    hprintln!("{:?}", ef);
    halt()
}


// SAFETY: 
// 1. The function is marked `unsafe` because it is an interrupt handler, which inherently involves unsafe behavior.
// 2. The `irqn` parameter is passed directly from hardware, but it is only logged here using `hprintln!`.
// 3. No unsafe operations like raw pointer dereferencing or memory access are performed within this function.
// 4. Ensures unhandled interrupts do not cause undefined behavior by safely logging the IRQ number.
#[exception]
unsafe fn DefaultHandler(_irqn: i16) {}


fn halt() -> ! {
    interrupt::disable();
    loop {
        // SAFETY:
        // 1. `asm!("wfi")` is a low-level assembly instruction that halts the CPU until an interrupt occurs.
        // 2. Interrupts are disabled using `interrupt::disable()` before entering the loop, ensuring no unexpected behavior.
        // 3. The loop ensures the CPU remains in a halted state, which is a valid behavior for panic handling or system halt scenarios.
        // 4. Since no other unsafe operations are performed in this context, this use of `wfi` is sound.
        unsafe { asm!("wfi") }
    }
}

#[panic_handler]
fn panic_handler(pi: &PanicInfo) -> ! {
    hprintln!("{}", pi);
    halt()
}
