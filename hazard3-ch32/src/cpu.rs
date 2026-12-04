//! QingKe V4B CPU primitives.

pub use qingke::riscv::asm::{nop, wfi};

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
    let gintenr = qingke::register::gintenr::read();
    gintenr != 0
}

/// Disable global machine interrupts.
pub fn interrupt_disable() {
    qingke::register::gintenr::set_disable();
}

/// Enable global machine interrupts.
pub fn interrupt_enable() {
    unsafe { qingke::register::gintenr::set_enable() };
}
