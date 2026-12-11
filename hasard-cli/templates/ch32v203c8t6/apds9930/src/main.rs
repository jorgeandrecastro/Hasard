#![no_std]
#![no_main]

use core::fmt::Write as _;
use core::future::Future;
use core::pin::pin;
use core::task::{Context, Poll, Waker};

use hasard_apds9930::{Apds9930, TimerDelay};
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
type Sensor = Apds9930<SharedI2c, TimerDelay>;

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

struct Reading {
    clear: u16,
    ir: u16,
    proximity: u16,
}

enum SensorState {
    Reading(Reading),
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
    oled.draw_text(8, 3, "APDS9930 + SSD1306");
    oled.draw_text(8, 5, "booting...");
    oled.flush().await.is_ok()
}

fn draw_id_line(oled: &mut Display, id: Option<u8>) {
    match id {
        Some(0x39) => {
            oled.draw_text(8, 4, "ID 0x39 APDS9930");
        }
        Some(0x12) => {
            oled.draw_text(8, 4, "ID 0x12 APDS9930");
        }
        Some(0xAB) => {
            oled.draw_text(8, 4, "ID 0xAB APDS9960");
        }
        Some(0x9C) => {
            oled.draw_text(8, 4, "ID 0x9C APDS9960");
        }
        Some(0xA8) => {
            oled.draw_text(8, 4, "ID 0xA8 APDS9960");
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

fn draw_dashboard(oled: &mut Display, state: SensorState, id: Option<u8>, updates: u32) {
    oled.clear();
    oled.draw_rect(0, 0, 127, 63, true);
    oled.draw_text(8, 0, "APDS9930 + OLED");

    match state {
        SensorState::Reading(reading) => {
            let mut light = LineBuf::<20>::new();
            let _ = write!(light, "Light: {}", reading.clear);
            oled.draw_text(8, 2, light.as_str());

            let mut ir = LineBuf::<20>::new();
            let _ = write!(ir, "IR: {}", reading.ir);
            oled.draw_text(8, 4, ir.as_str());

            let mut proximity = LineBuf::<20>::new();
            let _ = write!(proximity, "Prox: {}", reading.proximity);
            oled.draw_text(8, 6, proximity.as_str());
        }
        SensorState::NoData => {
            oled.draw_text(8, 2, "APDS9930 no data");
            draw_id_line(oled, id);
            oled.draw_text(8, 6, "retrying...");
        }
        SensorState::Absent => {
            oled.draw_text(8, 2, "APDS9930 absent");
            draw_id_line(oled, id);
        }
    }

    let mut status = LineBuf::<20>::new();
    let _ = write!(status, "upd: {updates}");
    oled.draw_text(84, 6, status.as_str());
}

async fn read_sensor(sensor: &mut Sensor) -> Option<Reading> {
    const POLL_STEP_MS: u64 = 20;
    const POLL_TRIES: u32 = 25;

    sensor.enable_light().await.ok()?;
    sensor.enable_proximity().await.ok()?;

    let mut light_ready = false;
    let mut proximity_ready = false;
    for _ in 0..POLL_TRIES {
        Timer::after(Duration::from_millis(POLL_STEP_MS)).await;
        let status = sensor.status().await.ok()?;
        light_ready |= status.light_valid;
        proximity_ready |= status.proximity_valid;
        if light_ready && proximity_ready {
            break;
        }
    }
    if !light_ready || !proximity_ready {
        return None;
    }

    let light = sensor.light().await.ok()?;
    let proximity = sensor.proximity().await.ok()?;

    Some(Reading {
        clear: light.clear,
        ir: light.ir,
        proximity,
    })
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
    let mut sensor_ready = sensor.init().await.is_ok();
    let mut updates: u32 = 0;

    loop {
        if !sensor_ready {
            sensor_ready = sensor.init().await.is_ok();
        }

        let state = if sensor_ready {
            match read_sensor(&mut sensor).await {
                Some(reading) => SensorState::Reading(reading),
                None => {
                    sensor_ready = false;
                    SensorState::NoData
                }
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
