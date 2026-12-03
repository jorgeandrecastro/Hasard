//! ESP32-C3 RISC-V CPU primitives.

#[inline]
pub fn delay(cycles: u32) {
    let mut remaining = cycles;
    while remaining != 0 {
        nop();
        remaining -= 1;
    }
}

#[inline]
pub fn nop() {
    unsafe { core::arch::asm!("nop", options(nomem, nostack, preserves_flags)) }
}

#[inline]
pub fn wfi() {
    unsafe { core::arch::asm!("wfi", options(nomem, nostack, preserves_flags)) }
}
