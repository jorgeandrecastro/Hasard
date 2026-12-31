#![no_std]
#![no_main]

use core::fmt::Write as _;
use core::sync::atomic::{AtomicU32, Ordering};

use hasard_executor::Spawner;
use hasard_rp as hal;
use hasard_rp::bind_interrupts;
use hasard_rp::executor::Executor;
use hasard_rp::gpio::{Level, Output};
use hasard_rp::i2c;
use hasard_rp::peripherals::I2C0;
use hasard_rp::time::Hertz;
use hasard_ssd1306::Ssd1306;
use hasard_sync::blocking_mutex::raw::CriticalSectionRawMutex;
use hasard_sync::signal::Signal;
use hasard_time::{Duration, Ticker, Timer};
use panic_halt as _;
use rp2350_riscv_linker as _;

static TICKS: AtomicU32 = AtomicU32::new(0);
static WAKE: Signal<CriticalSectionRawMutex, u32> = Signal::new();

bind_interrupts!(struct Irqs {
    I2C0_IRQ => i2c::InterruptHandler<I2C0>;
});

struct LineBuf {
    buf: [u8; 32],
    len: usize,
}
impl LineBuf {
    const fn new() -> Self {
        Self { buf: [0; 32], len: 0 }
    }
    fn as_str(&self) -> &str {
        core::str::from_utf8(&self.buf[..self.len]).unwrap_or("")
    }
    fn clear(&mut self) {
        self.len = 0;
    }
}
impl core::fmt::Write for LineBuf {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        let b = s.as_bytes();
        let n = b.len().min(self.buf.len().saturating_sub(self.len));
        self.buf[self.len..self.len + n].copy_from_slice(&b[..n]);
        self.len += n;
        Ok(())
    }
}

#[hasard_executor::task]
async fn heartbeat(mut led: Output<'static>) {
    // Visible heartbeat: short blink every 1 s.
    loop {
        led.set_high();
        Timer::after(Duration::from_millis(80)).await;
        led.set_low();
        Timer::after(Duration::from_millis(920)).await;
        let n = TICKS.fetch_add(1, Ordering::Relaxed) + 1;
        // Software wake (same-core): validates low-power-idle wake path.
        WAKE.signal(n);
    }
}

#[hasard_executor::main(executor = "hasard_rp::executor::Executor", entry = "riscv_rt::entry")]
async fn main(spawner: Spawner) {
    let p = hal::init(Default::default());
    let led = Output::new(p.PIN_25, Level::Low);

    spawner.spawn(heartbeat(led).expect("spawn heartbeat"));

    let mut config = i2c::Config::default();
    config.frequency = Hertz(100_000);
    let mut i2c = i2c::I2c::new(p.I2C0, p.PIN_5, p.PIN_4, Irqs, config);
    let addr = if i2c.write(0x3Cu8, &[0x00]).await.is_ok() { 0x3C } else { 0x3D };
    let mut oled = Ssd1306::new(i2c, addr);
    while oled.init().await.is_err() {
        Timer::after(Duration::from_millis(100)).await;
    }

    let mut line = LineBuf::new();
    let mut ticker = Ticker::every(Duration::from_secs(2));
    loop {
        // Timer wake + software signal wake.
        let n = match hasard_futures::select::select(WAKE.wait(), ticker.next()).await {
            hasard_futures::select::Either::First(v) => v,
            hasard_futures::select::Either::Second(_) => TICKS.load(Ordering::Relaxed),
        };

        line.clear();
        let _ = write!(&mut line, "tick: {}", n);
        oled.clear();
        let _ = oled.draw_str(0, 0, b"low-power-idle");
        let _ = oled.draw_str(0, 2, line.as_str().as_bytes());
        let _ = oled.draw_str(0, 4, b"WFE+signal OK");
        let _ = oled.flush().await;
    }
}
