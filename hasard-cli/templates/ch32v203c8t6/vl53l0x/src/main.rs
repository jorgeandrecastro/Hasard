#![no_std]
#![no_main]

use core::fmt::Write as _;
use core::future::Future;
use core::pin::pin;
use core::task::{Context, Poll, Waker};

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
use hasard_vl53l0x::{Range, RangeStatus, TimerDelay, Vl53l0x};
use panic_halt as _;

type Bus = I2c<I2c1, PB6, PB7>;
type SharedBus = Mutex<CriticalSectionRawMutex, Bus>;
type SharedI2c = I2cDevice<'static, CriticalSectionRawMutex, Bus>;
type Display = Ssd1306<SharedI2c>;
type Sensor = Vl53l0x<SharedI2c, TimerDelay>;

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

enum SensorState {
    Reading(Range),
    NoData,
    Absent,
}

async fn splash(oled: &mut Display) -> bool {
    if oled.init().await.is_err() {
        return false;
    }

    oled.clear();
    oled.draw_rect(0, 0, 127, 63, true);
    oled.draw_text(8, 1, "Hasard CH32");
    oled.draw_text(8, 3, "VL53L0X + SSD1306");
    oled.draw_text(8, 5, "booting...");
    oled.flush().await.is_ok()
}

fn draw_id_line(oled: &mut Display, id: Option<u8>) {
    match id {
        Some(0xEE) => {
            oled.draw_text(8, 4, "ID 0xEE VL53L0X");
        }
        Some(id) => {
            let mut line = LineBuf::<20>::new();
            let _ = write!(line, "ID: 0x{id:02X}");
            oled.draw_text(8, 4, line.as_str());
        }
        None => {
            oled.draw_text(8, 4, "I2C: no answer");
        }
    }
}

fn status_name(status: RangeStatus) -> &'static str {
    match status {
        RangeStatus::Valid => "Valid",
        RangeStatus::SignalFail => "Signal weak",
        RangeStatus::MinRange => "Too close",
        RangeStatus::PhaseFail => "Phase fail",
        RangeStatus::HardwareFail => "HW fail",
        RangeStatus::NoMeasurement => "No meas.",
    }
}

fn draw_dashboard(oled: &mut Display, state: SensorState, id: Option<u8>, updates: u32) {
    oled.clear();
    oled.draw_rect(0, 0, 127, 63, true);
    oled.draw_text(8, 0, "VL53L0X + OLED");

    match state {
        SensorState::Reading(range) => {
            let mut distance = LineBuf::<20>::new();
            if range.is_out_of_range() {
                let _ = write!(distance, "Dist: >1200 mm");
            } else {
                let _ = write!(distance, "Dist: {} mm", range.distance_mm);
            }
            oled.draw_text(8, 2, distance.as_str());

            if range.is_out_of_range() {
                oled.draw_text(8, 4, "Out of range");
            } else {
                let mut status = LineBuf::<20>::new();
                let _ = write!(status, "Status: {}", status_name(range.status));
                oled.draw_text(8, 4, status.as_str());
            }
        }
        SensorState::NoData => {
            oled.draw_text(8, 2, "VL53L0X no data");
            draw_id_line(oled, id);
            oled.draw_text(8, 6, "retrying...");
        }
        SensorState::Absent => {
            oled.draw_text(8, 2, "VL53L0X absent");
            draw_id_line(oled, id);
            oled.draw_text(8, 6, "retrying...");
        }
    }

    let mut status = LineBuf::<20>::new();
    let _ = write!(status, "upd: {updates}");
    oled.draw_text(84, 6, status.as_str());
}

async fn run(bus: &'static SharedBus) -> ! {
    let mut oled = Ssd1306::new(SharedI2c::new(bus), 0x3C);

    loop {
        if splash(&mut oled).await {
            break;
        }
        Timer::after(Duration::from_millis(500)).await;
    }

    let mut sensor = Sensor::new_with_timer(SharedI2c::new(bus));
    let mut updates: u32 = 0;

    loop {
        let state = if sensor.init().await.is_ok() {
            match sensor.read_range_single().await {
                Ok(range) => SensorState::Reading(range),
                Err(_) => SensorState::NoData,
            }
        } else {
            SensorState::Absent
        };

        let id = sensor.read_id().await.ok();

        draw_dashboard(&mut oled, state, id, updates);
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
