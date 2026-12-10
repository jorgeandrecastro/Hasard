#![no_std]
#![no_main]

use core::fmt::Write as _;
use core::future::Future;
use core::pin::pin;
use core::task::{Context, Poll, Waker};

use hasard_aht10::{Aht10, TimerDelay};
use hasard_ch32::{
    entry,
    gpio::{PB6, PB7},
    i2c::{Config, I2c, I2c1},
};
use hasard_ssd1306::Ssd1306;
use panic_halt as _;

fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let waker = Waker::noop();
    let mut context = Context::from_waker(waker);
    loop {
        if let Poll::Ready(output) = future.as_mut().poll(&mut context) {
            return output;
        }
        core::hint::spin_loop();
    }
}

struct LineBuf<const N: usize> {
    buf: [u8; N],
    len: usize,
}

impl<const N: usize> LineBuf<N> {
    const fn new() -> Self {
        Self { buf: [0; N], len: 0 }
    }

    fn as_str(&self) -> &str {
        core::str::from_utf8(&self.buf[..self.len]).unwrap_or("")
    }
}

impl<const N: usize> core::fmt::Write for LineBuf<N> {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        let bytes = s.as_bytes();
        let avail = N.saturating_sub(self.len);
        let n = avail.min(bytes.len());
        self.buf[self.len..self.len + n].copy_from_slice(&bytes[..n]);
        self.len += n;
        Ok(())
    }
}

fn fmt_milli(value: i32, unit: &str) -> LineBuf<24> {
    let mut line = LineBuf::<24>::new();
    let sign = if value < 0 { "-" } else { "" };
    let value = value.unsigned_abs();
    let whole = value / 1000;
    let frac = (value % 1000) / 10;
    let _ = write!(line, "{sign}{whole}.{frac:02}{unit}");
    line
}

async fn run(mut i2c: I2c<I2c1, PB6, PB7>) -> ! {
    let mut sensor = Aht10::new_with_timer(i2c);
    if sensor.init().await.is_err() {
        loop {
            core::hint::spin_loop();
        }
    }

    loop {
        let reading = sensor.measure_with_retry(2).await;
        let (bus, _delay) = sensor.release();
        i2c = bus;

        let mut oled = Ssd1306::new(i2c, 0x3C);
        if oled.init().await.is_ok() {
            oled.clear();
            oled.draw_rect(0, 0, 127, 63, true);
            oled.draw_text(8, 1, "AHT10 + SSD1306");
            match reading {
                Ok(m) => {
                    let t = fmt_milli(m.temperature_milli_celsius(), " C");
                    let h = fmt_milli(m.humidity_milli_percent() as i32, " %");
                    oled.draw_text(8, 3, "Temp:");
                    oled.draw_text(56, 3, t.as_str());
                    oled.draw_text(8, 5, "Hum :");
                    oled.draw_text(56, 5, h.as_str());
                }
                Err(_) => {
                    oled.draw_text(8, 3, "Sensor error");
                    oled.draw_text(8, 5, "Retrying...");
                }
            }
            let _ = oled.flush().await;
        }
        i2c = oled.release();
        sensor = Aht10::new(i2c, TimerDelay);

        for _ in 0..500_000 {
            core::hint::spin_loop();
        }
    }
}

#[entry]
fn main() -> ! {
    hasard_ch32::time_driver::init();

    let i2c = I2c::<I2c1, PB6, PB7>::new(
        PB6::new(),
        PB7::new(),
        Config::default().frequency(100_000),
    )
    .expect("PB6/PB7 I2C1 pins");

    block_on(run(i2c))
}
