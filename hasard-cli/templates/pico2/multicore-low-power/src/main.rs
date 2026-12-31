#![no_std]
#![no_main]

use core::ptr::addr_of_mut;
use core::sync::atomic::{AtomicU32, Ordering};

use hasard_rp as hal;
use hasard_rp::bind_interrupts;
use hasard_rp::executor::Executor;
use hasard_rp::gpio::{Level, Output};
use hasard_rp::i2c;
use hasard_rp::multicore::{Stack, spawn_core1};
use hasard_rp::peripherals::I2C0;
use hasard_rp::time::Hertz;
use hasard_ssd1306::Ssd1306;
use hasard_time::{Duration, Ticker, Timer};
use panic_halt as _;
use rp2350_riscv_linker as _;
use static_cell::StaticCell;

static mut CORE1_STACK: Stack<4096> = Stack::new();
static EXECUTOR0: StaticCell<Executor> = StaticCell::new();
static EXECUTOR1: StaticCell<Executor> = StaticCell::new();

static CORE0_TICKS: AtomicU32 = AtomicU32::new(0);
static CORE1_TICKS: AtomicU32 = AtomicU32::new(0);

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
async fn core0_led(mut led: Output<'static>) {
    loop {
        led.set_high();
        Timer::after(Duration::from_millis(80)).await;
        led.set_low();
        Timer::after(Duration::from_millis(920)).await;
        CORE0_TICKS.fetch_add(1, Ordering::Relaxed);
    }
}

#[hasard_executor::task]
async fn core1_oled(
    i2c0: hal::Peri<'static, I2C0>,
    scl: hal::Peri<'static, hal::peripherals::PIN_5>,
    sda: hal::Peri<'static, hal::peripherals::PIN_4>,
) {
    let mut config = i2c::Config::default();
    config.frequency = Hertz(100_000);
    let mut i2c_bus = i2c::I2c::new(i2c0, scl, sda, Irqs, config);
    let addr = if i2c_bus.write(0x3Cu8, &[0x00]).await.is_ok() { 0x3C } else { 0x3D };
    let mut oled = Ssd1306::new(i2c_bus, addr);
    while oled.init().await.is_err() {
        Timer::after(Duration::from_millis(100)).await;
    }

    let mut line = LineBuf::new();
    let mut ticker = Ticker::every(Duration::from_millis(500));
    loop {
        ticker.next().await;
        CORE1_TICKS.fetch_add(1, Ordering::Relaxed);
        line.clear();
        let _ = core::fmt::write(
            &mut line,
            format_args!(
                "c0:{} c1:{}",
                CORE0_TICKS.load(Ordering::Relaxed),
                CORE1_TICKS.load(Ordering::Relaxed)
            ),
        );
        oled.clear();
        let _ = oled.draw_str(0, 0, b"multicore+lpi");
        let _ = oled.draw_str(0, 2, line.as_str().as_bytes());
        let _ = oled.draw_str(0, 4, b"core0 LED 1s");
        let _ = oled.draw_str(0, 6, b"core1 OLED .5s");
        let _ = oled.flush().await;
    }
}

#[riscv_rt::entry]
fn main() -> ! {
    let p = hal::init(Default::default());
    let led = Output::new(p.PIN_25, Level::Low);

    spawn_core1(
        p.CORE1,
        unsafe { &mut *addr_of_mut!(CORE1_STACK) },
        move || {
            let executor1 = EXECUTOR1.init(Executor::new());
            executor1.run(|spawner| {
                spawner.spawn(core1_oled(p.I2C0, p.PIN_5, p.PIN_4).expect("core1_oled"));
            });
        },
    );

    let executor0 = EXECUTOR0.init(Executor::new());
    executor0.run(|spawner| {
        spawner.spawn(core0_led(led).expect("core0_led"));
    })
}
