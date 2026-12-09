//! Polling Hasard time driver backed by the CH32V203 SYSTICK.

use core::task::Waker;

use hasard_time_driver::{Driver, time_driver_impl};

struct Ch32TimeDriver;

time_driver_impl!(static TIME_DRIVER: Ch32TimeDriver = Ch32TimeDriver);

impl Driver for Ch32TimeDriver {
    fn now(&self) -> u64 {
        crate::pac::SYSTICK.cntl().read() as u64
    }

    fn schedule_wake(&self, _at: u64, _waker: &Waker) {}
}

/// Initialize SYSTICK as a 1 MHz up-counting time base.
///
/// The CH32V203 HSI runs at 8 MHz by default, so HCLK/8 is selected.
pub fn init() {
    let systick = crate::pac::SYSTICK;
    systick.cntl().write(|v| *v = 0);
    systick.cmph().write(|v| *v = 0xffff_ffff);
    systick.cmpl().write(|v| *v = 0xffff_ffff);
    systick.ctlr().modify(|v| {
        v.set_stclk(crate::pac::systick::vals::Stclk::HCLK_DIV8);
        v.set_mode(crate::pac::systick::vals::Mode::UPCOUNT);
        v.set_stre(true);
        v.set_ste(true);
    });
}
