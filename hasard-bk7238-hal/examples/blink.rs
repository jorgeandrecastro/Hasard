#![no_std]
#![no_main]

use hasard_bk7238_hal::gpio::Pin;
use hasard_bk7238_hal::pac;
use hasard_bk7238_hal::time_driver::{init as timer_init, now_micros};
use hasard_bk7238_hal::wdt::feed as wdt_feed;
use panic_halt as _;

fn delay_ms(ms: u64) {
    let start = now_micros();
    while now_micros().wrapping_sub(start) < ms * 1_000 {
        wdt_feed(&unsafe { pac::Wdt::steal() });
        core::hint::spin_loop();
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn main() -> ! {
    let per = unsafe { pac::Peripherals::steal() };
    wdt_feed(&per.wdt);
    timer_init(&per.icu, &per.timer);

    let mut led = Pin::<6>::new().into_output(false);
    let mut high = true;
    loop {
        wdt_feed(&unsafe { pac::Wdt::steal() });
        if high { led.set_high(); } else { led.set_low(); }
        high = !high;
        delay_ms(500);
    }
}
