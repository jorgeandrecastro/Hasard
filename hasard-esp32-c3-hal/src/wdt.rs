//! Watchdog timer (MWDT) for ESP32-C3 (TIMG0/TIMG1).

use crate::pac;

const WDT_UNLOCK: u32 = 0x50D8_3AA1;

fn regs0() -> pac::TIMG0 {
    unsafe { pac::TIMG0::steal() }
}
fn regs1() -> pac::TIMG1 {
    unsafe { pac::TIMG1::steal() }
}

fn enable_clocks() {
    let system = unsafe { pac::SYSTEM::steal() };
    system.perip_clk_en0().modify(|_, w| {
        w.timers_clk_en().set_bit();
        w.timergroup_clk_en().set_bit();
        w.timergroup1_clk_en().set_bit()
    });
}

fn unlock0() {
    regs0()
        .wdtwprotect()
        .write(|w| unsafe { w.wdt_wkey().bits(WDT_UNLOCK) });
}
fn lock0() {
    regs0().wdtwprotect().write(|w| unsafe { w.bits(0) });
}
fn unlock1() {
    regs1()
        .wdtwprotect()
        .write(|w| unsafe { w.wdt_wkey().bits(WDT_UNLOCK) });
}
fn lock1() {
    regs1().wdtwprotect().write(|w| unsafe { w.bits(0) });
}

/// Disable the TIMG0 MWDT (often enabled by bootloader).
pub fn disable_timg0() {
    enable_clocks();
    unlock0();
    let r = regs0();
    r.wdtconfig0().modify(|_, w| w.wdt_en().clear_bit());
    r.wdtfeed().write(|w| unsafe { w.wdt_feed().bits(1) });
    lock0();
}

/// Disable the TIMG1 MWDT.
pub fn disable_timg1() {
    enable_clocks();
    unlock1();
    let r = regs1();
    r.wdtconfig0().modify(|_, w| w.wdt_en().clear_bit());
    r.wdtfeed().write(|w| unsafe { w.wdt_feed().bits(1) });
    lock1();
}

/// Feed (kick) TIMG0 MWDT.
pub fn feed_timg0() {
    unlock0();
    regs0().wdtfeed().write(|w| unsafe { w.wdt_feed().bits(1) });
    lock0();
}

/// Feed (kick) TIMG1 MWDT.
pub fn feed_timg1() {
    unlock1();
    regs1().wdtfeed().write(|w| unsafe { w.wdt_feed().bits(1) });
    lock1();
}

/// Configure and enable TIMG0 MWDT with a stage-0 timeout (cycles of prescaled clock).
///
/// `prescaler` divides APB clock (typ. 80MHz), `timeout` is the stage-0 threshold.
pub fn enable_timg0(prescaler: u16, timeout: u32) {
    enable_clocks();
    unlock0();
    let r = regs0();
    r.wdtconfig0().modify(|_, w| {
        w.wdt_en().clear_bit();
        unsafe {
            w.wdt_stg0().bits(3);
            w.wdt_stg1().bits(0);
            w.wdt_stg2().bits(0);
            w.wdt_stg3().bits(0);
        }
        w
    });
    r.wdtconfig1()
        .modify(|_, w| unsafe { w.wdt_clk_prescale().bits(prescaler) });
    r.wdtconfig2().write(|w| unsafe { w.bits(timeout) });
    r.wdtconfig0().modify(|_, w| {
        w.wdt_en().set_bit();
        w.wdt_conf_update_en().set_bit()
    });
    r.wdtfeed().write(|w| unsafe { w.wdt_feed().bits(1) });
    lock0();
}

/// Read TIMG0 WDT enabled state.
pub fn timg0_enabled() -> bool {
    regs0().wdtconfig0().read().wdt_en().bit_is_set()
}
