//! BK7238 watchdog reload (two-key sequence).
//!
//! The bootloader leaves the hardware watchdog running; an application
//! that never reloads it is reset after the configured period (~16 s).
//! Reload follows SDK `wdt_ctrl(WCMD_RELOAD_PERIOD)`: write the period
//! with key `0x5A`, wait ~200 us, write the period with key `0xA5`.

use crate::pac;
use crate::time_driver::now_micros;

const WDT_1ST_KEY: u32 = 0x5A << 16;
const WDT_2ND_KEY: u32 = 0xA5 << 16;

/// Reload the watchdog using the period currently programmed in
/// `ctrl_reg`. Requires [`crate::time_driver::init`] to have run
/// (uses TIMER0 for the mandatory 200 us key delay).
pub fn feed(wdt: &pac::Wdt) {
    let period = u32::from(wdt.ctrl_reg().read().wdt_period().bits());
    wdt.ctrl_reg().write(|w| unsafe { w.bits(WDT_1ST_KEY | period) });
    let start = now_micros();
    while now_micros().wrapping_sub(start) < 200 {
        core::hint::spin_loop();
    }
    wdt.ctrl_reg().write(|w| unsafe { w.bits(WDT_2ND_KEY | period) });
}
