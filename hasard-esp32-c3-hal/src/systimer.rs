//! System timer (SYSTIMER) for ESP32-C3.

use crate::pac;

fn regs() -> pac::SYSTIMER {
    unsafe { pac::SYSTIMER::steal() }
}

fn enable_clock() {
    let system = unsafe { pac::SYSTEM::steal() };
    system.perip_clk_en0().modify(|_, w| w.systimer_clk_en().set_bit());
    system.perip_rst_en0().modify(|_, w| w.systimer_rst().clear_bit());
}

/// Read UNIT0 counter (52-bit value, ticks at 16 MHz from XTAL).
pub fn unit0() -> u64 {
    enable_clock();
    let r = regs();
    // latch value into registers
    r.unit0_op().write(|w| w.timer_unit0_update().set_bit());
    while !r.unit0_op().read().timer_unit0_value_valid().bit_is_set() {}
    let hi = r.unit0_value_hi().read().timer_unit0_value_hi().bits() as u64;
    let lo = r.unit0_value_lo().read().timer_unit0_value_lo().bits() as u64;
    (hi << 32) | lo
}

/// Read UNIT1 counter (52-bit value).
pub fn unit1() -> u64 {
    enable_clock();
    let r = regs();
    r.unit1_op().write(|w| w.timer_unit1_update().set_bit());
    while !r.unit1_op().read().timer_unit1_value_valid().bit_is_set() {}
    let hi = r.unit1_value_hi().read().timer_unit1_value_hi().bits() as u64;
    let lo = r.unit1_value_lo().read().timer_unit1_value_lo().bits() as u64;
    (hi << 32) | lo
}
