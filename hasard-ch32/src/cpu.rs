//! QingKe V4B CPU primitives.

pub use riscv::asm::{nop, wfi};

/// Wait for an interrupt or event.
pub fn wfe() {
    unsafe { core::arch::asm!("slt x0, x0, x0") }
}

/// Busy-wait for approximately `cycles` instructions.
#[inline]
pub fn delay(cycles: u32) {
    let mut remaining = cycles;
    while remaining != 0 {
        nop();
        remaining -= 1;
    }
}

/// Return whether global machine interrupts are enabled.
pub fn interrupts_enabled() -> bool {
    riscv::register::mstatus::read().mie()
}

/// Disable global machine interrupts.
pub fn interrupt_disable() {
    riscv::interrupt::disable();
    unsafe { core::arch::asm!("csrci 0x804, 0x1") };
}

/// Enable global machine interrupts.
pub fn interrupt_enable() {
    unsafe { riscv::interrupt::enable() };
    unsafe { core::arch::asm!("csrsi 0x804, 0x1") };
}
