#![no_std]
#![no_main]

use hasard_rp as hal;
use hasard_rp::aon_timer::{self, AonTimer, AlarmWakeMode, ClockSource};
use hasard_rp::bind_interrupts;
use hasard_rp::dormant::{self, DormantConfig, WakeSource};
use hasard_rp::gpio::{Level, Output, Pull};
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

fn blink(led: &mut Output<'static>, n: u8, on: u32, off: u32) {
    let mut i = 0;
    while i < n {
        led.set_high();
        delay_cycles(on);
        led.set_low();
        delay_cycles(off);
        i += 1;
    }
}

#[riscv_rt::entry]
fn main() -> ! {
    let p = hal::init(Default::default());
    let mut led = Output::new(p.PIN_25, Level::Low);

    let wake = dormant::last_swcore_wake_source();
    // Boot marker: 1 = reset/other, 2 = GPIO wake, 3 = alarm wake.
    match wake {
        WakeSource::Alarm => blink(&mut led, 3, 120_000, 120_000),
        WakeSource::Gpio(_) => blink(&mut led, 2, 120_000, 120_000),
        _ => blink(&mut led, 1, 300_000, 150_000),
    }

    // GPIO wake (optional): pull BOOTSEL-adjacent user wiring is board-specific,
    // so default demo uses onboard-run-safe GPIO14 pulled up, wake on low.
    let _btn = hal::gpio::Input::new(p.PIN_14, Pull::Up);
    let _gpio_wake = dormant::GpioWake::configure_gpio(
        0,
        14,
        dormant::WakeDirection::LowFalling,
        dormant::WakeMode::Edge,
    );

    // AON timer dormant wake (LPOSC required for DORMANT).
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
