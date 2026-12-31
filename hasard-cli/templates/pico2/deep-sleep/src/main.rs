#![no_std]
#![no_main]

use hasard_rp as hal;
use hasard_rp::aon_timer::{self, AonTimer, AlarmWakeMode, ClockSource};
use hasard_rp::bind_interrupts;
use hasard_rp::dormant::{self, DormantConfig};
use hasard_rp::gpio::{Level, Output};
use hasard_time::Duration;
use panic_halt as _;
use rp2350_riscv_linker as _;

bind_interrupts!(struct Irqs {
    POWMAN_IRQ_TIMER => aon_timer::InterruptHandler;
});

fn delay_cycles(mut n: u32) {
    while n != 0 {
        core::hint::spin_loop();
        n -= 1;
    }
}

#[riscv_rt::entry]
fn main() -> ! {
    let p = hal::init(Default::default());
    let mut led = Output::new(p.PIN_25, Level::Low);

    let _wake = dormant::last_swcore_pwrup_source();

    // Visible boot marker (wake = reboot).
    led.set_high();
    delay_cycles(300_000);
    led.set_low();
    delay_cycles(150_000);

    // Configure AON timer for dormant wake (LPOSC required for DORMANT).
    let mut timer = AonTimer::new(
        p.POWMAN,
        Irqs,
        aon_timer::Config {
            clock_source: ClockSource::Lposc,
            clock_freq_khz: 32,
            alarm_wake_mode: AlarmWakeMode::DormantOnly,
        },
    );
    if timer.is_running() {
        timer.stop();
    }
    timer.set_counter(0);
    timer.start();
    let _ = timer.set_alarm_after(Duration::from_secs(5));

    // Small settle delay before power transition.
    delay_cycles(100_000);

    match dormant::go_dormant(DormantConfig::default()) {
        Ok(never) => match never {},
        Err(_e) => loop {
            // Dormant refused (no wake source): blink fast.
            led.toggle();
            delay_cycles(2_000_000);
        },
    }
}
