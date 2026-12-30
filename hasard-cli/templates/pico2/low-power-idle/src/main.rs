#![no_std]
#![no_main]

use core::sync::atomic::{AtomicU32, Ordering};

use hasard_executor::Spawner;
use hasard_rp as hal;
use hasard_rp::gpio::{Level, Output};
use hasard_time::{Duration, Ticker};
use panic_halt as _;
use rp2350_riscv_linker as _;

static TICKS: AtomicU32 = AtomicU32::new(0);

#[hasard_executor::task]
async fn heartbeat(mut led: Output<'static>) {
    // Visible heartbeat: short blink every 1 s.
    // If low-power-idle is enabled, CPU sleeps in WFI between ticks.
    loop {
        led.set_high();
        hasard_time::Timer::after(Duration::from_millis(80)).await;
        led.set_low();
        hasard_time::Timer::after(Duration::from_millis(920)).await;
        TICKS.fetch_add(1, Ordering::Relaxed);
    }
}

#[hasard_executor::task]
async fn report() {
    // Secondary periodic task proves scheduler/timer wakeups keep working.
    let mut ticker = Ticker::every(Duration::from_secs(5));
    loop {
        ticker.next().await;
        let _n = TICKS.load(Ordering::Relaxed);
        // No UART/USB output by default: observe LED heartbeat + current draw.
        // If heartbeat stops, low-power idle broke wakeup.
        let _ = _n;
    }
}

#[hasard_executor::main(entry = "riscv_rt::entry")]
async fn main(spawner: Spawner) {
    let p = hal::init(Default::default());
    let led = Output::new(p.PIN_25, Level::Low);

    spawner.spawn(heartbeat(led).expect("spawn heartbeat"));
    spawner.spawn(report().expect("spawn report"));
}
