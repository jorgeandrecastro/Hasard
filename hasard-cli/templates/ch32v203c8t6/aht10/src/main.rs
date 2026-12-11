#![no_std]
#![no_main]

use core::fmt::Write as _;
use core::future::Future;
use core::pin::pin;
use core::task::{Context, Poll, Waker};

use hasard_aht10::{Aht10, Measurement};
use hasard_ch32::{
    entry,
    gpio::{PB6, PB7},
    i2c::{Config, I2c, I2c1},
    time::{Duration, Timer},
};
use hasard_embedded_hal::shared_bus::asynch::i2c::I2cDevice;
use hasard_ssd1306::Ssd1306;
use hasard_sync::{
    blocking_mutex::raw::CriticalSectionRawMutex,
    mutex::Mutex,
    once_lock::OnceLock,
};
use panic_halt as _;

type Bus = I2c<I2c1, PB6, PB7>;
type SharedBus = Mutex<CriticalSectionRawMutex, Bus>;
type SharedI2c = I2cDevice<'static, CriticalSectionRawMutex, Bus>;
type Display = Ssd1306<SharedI2c>;

static BUS: OnceLock<SharedBus> = OnceLock::new();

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

async fn splash(oled: &mut Display) -> bool {
    if oled.init().await.is_err() {
        return false;
    }

    oled.clear();
    oled.draw_rect(0, 0, 127, 63, true);
    oled.draw_text(8, 1, "Hasard CH32");
    oled.draw_text(8, 3, "AHT10 + SSD1306");
    oled.draw_text(8, 5, "booting...");
    oled.flush().await.is_ok()
}

fn draw_dashboard(oled: &mut Display, reading: Option<Measurement>, updates: u32) {
    oled.clear();
    oled.draw_rect(0, 0, 127, 63, true);
    oled.draw_text(8, 0, "AHT10 + SSD1306");

    match reading {
        Some(m) => {
            let t = fmt_milli(m.temperature_milli_celsius(), " C");
            let h = fmt_milli(m.humidity_milli_percent() as i32, " %");
            oled.draw_text(8, 2, "Temp:");
            oled.draw_text(56, 2, t.as_str());
            oled.draw_text(8, 4, "Hum :");
            oled.draw_text(56, 4, h.as_str());
        }
        None => {
            oled.draw_text(8, 2, "AHT10 absent");
            oled.draw_text(8, 4, "check wiring");
        }
    }

    let mut status = LineBuf::<20>::new();
    let _ = write!(status, "updates: {updates}");
    oled.draw_text(8, 6, status.as_str());
}

async fn run(bus: &'static SharedBus) -> ! {
    let mut oled = Ssd1306::new(SharedI2c::new(bus), 0x3C);

    loop {
        if splash(&mut oled).await {
            break;
        }
        Timer::after(Duration::from_millis(500)).await;
    }

    let mut sensor = Aht10::new_with_timer(SharedI2c::new(bus));
    let mut sensor_ready = sensor.init().await.is_ok();
    let mut updates: u32 = 0;

    loop {
        if !sensor_ready {
            sensor_ready = sensor.init().await.is_ok();
        }

        let reading = if sensor_ready {
            match sensor.measure_with_retry(1).await {
                Ok(measurement) => Some(measurement),
                Err(_) => {
                    sensor_ready = false;
                    None
                }
            }
        } else {
            None
        };

        draw_dashboard(&mut oled, reading, updates);
        let _ = oled.flush().await;

        updates = updates.wrapping_add(1);
        Timer::after(Duration::from_secs(1)).await;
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

    let bus = BUS.get_or_init(|| Mutex::new(i2c));

    block_on(run(bus))
}
