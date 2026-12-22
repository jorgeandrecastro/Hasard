#![no_std]
#![no_main]

use hasard_ch32::{gpio, iwdg, rcc};
use panic_halt as _;

fn delay_cycles(mut n: u32) { while n > 0 { core::hint::spin_loop(); n -= 1; } }
fn swj_free_pa15() {
    rcc::enable_afio();
    unsafe { let pcfr1 = 0x4001_0004u32 as *mut u32; let mut v = core::ptr::read_volatile(pcfr1); v &= !(0b111 << 24); v |= 0b010 << 24; core::ptr::write_volatile(pcfr1, v); }
}

#[hasard_ch32::entry]
fn main() -> ! {
    rcc::enable_gpioa();
    swj_free_pa15();

    let mut led = gpio::Pin::<0, 15>::new();
    led.configure(gpio::Mode::Output(gpio::Speed::Mhz2));
    led.set_high();
    let mut pa8 = gpio::Pin::<0, 8>::new();
    pa8.configure(gpio::Mode::Output(gpio::Speed::Mhz2));
    pa8.set_low();

    let cause = rcc::reset_cause();
    rcc::clear_reset_cause();

    if cause.iwdg {
        // PASS: came back from an IWDG reset. Keep petting so the PASS pattern stays stable.
        let wdg = iwdg::Iwdg::new_ms(1000);
        loop {
            wdg.pet();
            // fast double blink = IWDG reset detected
            led.set_low(); pa8.set_high(); delay_cycles(40_000);
            led.set_high(); pa8.set_low(); delay_cycles(40_000);
            led.set_low(); pa8.set_high(); delay_cycles(40_000);
            led.set_high(); pa8.set_low(); delay_cycles(300_000);
        }
    }

    // First boot: start watchdog (~1s), pet it a few times (slow blink), then stop petting.
    let wdg = iwdg::Iwdg::new_ms(1000);
    for _ in 0..5 {
        wdg.pet();
        led.set_low(); pa8.set_high(); delay_cycles(120_000);
        led.set_high(); pa8.set_low(); delay_cycles(120_000);
    }
    // Stop petting: IWDG should reset the MCU within ~1s.
    led.set_high();
    pa8.set_high();
    loop {
        // wait for watchdog reset
        core::hint::spin_loop();
    }
}
