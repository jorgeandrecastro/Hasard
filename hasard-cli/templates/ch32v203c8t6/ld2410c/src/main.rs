#![no_std]
#![no_main]

use core::fmt::{self, Write as _};
use core::future::Future;
use core::pin::pin;
use core::task::{Context, Poll, Waker};

use hasard_ch32::{
    entry,
    gpio::{PA10, PA9, PB6, PB7},
    i2c::{Config as I2cConfig, I2c, I2c1},
    time::{Duration, Timer},
    uart::{Config as UartConfig, Error as UartError, Uart1, Uart1Rx},
};
use hasard_embedded_hal::shared_bus::asynch::i2c::I2cDevice;
use hasard_ssd1306::Ssd1306;
use hasard_sync::{
    blocking_mutex::raw::CriticalSectionRawMutex,
    mutex::Mutex,
    once_lock::OnceLock,
};
use panic_halt as _;

const FRAME_HEADER: [u8; 4] = [0xF4, 0xF3, 0xF2, 0xF1];
const FRAME_TAIL: [u8; 4] = [0xF8, 0xF7, 0xF6, 0xF5];

const UART_BAUD: u32 = 256_000;

type Bus = I2c<I2c1, PB6, PB7>;
type SharedBus = Mutex<CriticalSectionRawMutex, Bus>;
type SharedI2c = I2cDevice<'static, CriticalSectionRawMutex, Bus>;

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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TargetState {
    NoTarget,
    Moving,
    Stationary,
    MovingAndStationary,
    Unknown(u8),
}

impl TargetState {
    fn label(self) -> &'static str {
        match self {
            TargetState::NoTarget => "No target",
            TargetState::Moving => "Moving",
            TargetState::Stationary => "Stationary",
            TargetState::MovingAndStationary => "Move + still",
            TargetState::Unknown(_) => "Unknown",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct RadarReading {
    state: TargetState,
    moving_dist_cm: u16,
    moving_energy: u8,
    stationary_dist_cm: u16,
    stationary_energy: u8,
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

impl<const N: usize> fmt::Write for LineBuf<N> {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        let bytes = s.as_bytes();
        let avail = N.saturating_sub(self.len);
        let n = avail.min(bytes.len());
        self.buf[self.len..self.len + n].copy_from_slice(&bytes[..n]);
        self.len += n;
        Ok(())
    }
}

fn parse_radar_frame(frame: &[u8]) -> Option<RadarReading> {
    if frame.len() < 12 || !frame.starts_with(&FRAME_HEADER) || !frame.ends_with(&FRAME_TAIL) {
        return None;
    }

    let payload_len = u16::from_le_bytes([frame[4], frame[5]]) as usize;
    if frame.len() != 4 + 2 + payload_len + 4 || payload_len < 7 {
        return None;
    }

    let payload = &frame[6..6 + payload_len];
    if !matches!(payload[0], 0x01 | 0x02) || payload[1] != 0xAA {
        return None;
    }

    let state = match payload[2] {
        0x00 => TargetState::NoTarget,
        0x01 => TargetState::Moving,
        0x02 => TargetState::Stationary,
        0x03 => TargetState::MovingAndStationary,
        other => TargetState::Unknown(other),
    };

    Some(RadarReading {
        state,
        moving_dist_cm: u16::from_le_bytes([payload[3], payload[4]]),
        moving_energy: payload[5],
        stationary_dist_cm: u16::from_le_bytes([payload[6], payload[7]]),
        stationary_energy: payload.get(8).copied().unwrap_or(0),
    })
}

fn drain_frames<F>(ring: &mut [u8], len: &mut usize, mut on_reading: F)
where
    F: FnMut(RadarReading),
{
    let mut i = 0;
    while i + FRAME_HEADER.len() <= *len {
        if ring[i..i + FRAME_HEADER.len()] == FRAME_HEADER {
            if let Some(rel_end) = ring[i + 6..*len]
                .windows(FRAME_TAIL.len())
                .position(|w| w == FRAME_TAIL)
            {
                let end = i + 6 + rel_end + FRAME_TAIL.len();
                if let Some(reading) = parse_radar_frame(&ring[i..end]) {
                    on_reading(reading);
                }
                i = end;
                continue;
            }
            break;
        }
        i += 1;
    }

    if i > 0 {
        ring.copy_within(i..*len, 0);
        *len -= i;
    }
}

async fn splash(oled: &mut Ssd1306<SharedI2c>) -> bool {
    if oled.init().await.is_err() {
        return false;
    }

    oled.clear();
    oled.draw_rect(0, 0, 127, 63, true);
    oled.draw_text(8, 1, "Hasard CH32");
    oled.draw_text(8, 3, "LD2410C + SSD1306");
    oled.draw_text(8, 5, "booting...");
    oled.flush().await.is_ok()
}

async fn show_waiting(oled: &mut Ssd1306<SharedI2c>) {
    oled.clear();
    oled.draw_rect(0, 0, 127, 63, true);
    oled.draw_text(8, 1, "LD2410C 24GHz");
    oled.draw_text(8, 3, "Waiting for UART...");
    oled.draw_text(8, 5, "TX->PA10 RX->PA9");
    let _ = oled.flush().await;
}

fn draw_dashboard(oled: &mut Ssd1306<SharedI2c>, reading: RadarReading, status: &str) {
    let mut state = LineBuf::<24>::new();
    let _ = write!(state, "State: {}", reading.state.label());

    let mut moving = LineBuf::<24>::new();
    let _ = write!(
        moving,
        "Move: {}cm {}%",
        reading.moving_dist_cm, reading.moving_energy
    );

    let mut stationary = LineBuf::<24>::new();
    let _ = write!(
        stationary,
        "Still: {}cm {}%",
        reading.stationary_dist_cm, reading.stationary_energy
    );

    oled.clear();
    oled.draw_rect(0, 0, 127, 63, true);
    oled.draw_text(8, 0, "LD2410C 24GHz");
    oled.draw_text(8, 2, state.as_str());
    oled.draw_text(8, 4, moving.as_str());
    oled.draw_text(8, 5, stationary.as_str());
    oled.draw_text(8, 6, status);
}

async fn run(bus: &'static SharedBus, rx: &mut Uart1Rx<PA10>) -> ! {
    let mut oled = Ssd1306::new(SharedI2c::new(bus), 0x3C);

    loop {
        if splash(&mut oled).await {
            break;
        }
        Timer::after(Duration::from_millis(500)).await;
    }

    show_waiting(&mut oled).await;

    let mut ring = [0_u8; 256];
    let mut ring_len = 0_usize;
    let mut chunk = [0_u8; 64];
    let mut last_reading: Option<RadarReading> = None;
    let mut updates: u32 = 0;

    loop {
        match rx.read_async(&mut chunk).await {
            Ok(0) => {}
            Ok(n) => {
                if ring_len + n > ring.len() {
                    ring_len = 0;
                }
                ring[ring_len..ring_len + n].copy_from_slice(&chunk[..n]);
                ring_len += n;

                let mut fresh = None;
                drain_frames(&mut ring, &mut ring_len, |reading| fresh = Some(reading));

                if let Some(reading) = fresh {
                    last_reading = Some(reading);
                    updates = updates.wrapping_add(1);
                    let mut status = LineBuf::<24>::new();
                    let _ = write!(status, "upd: {updates}");
                    draw_dashboard(&mut oled, reading, status.as_str());
                    let _ = oled.flush().await;
                }
            }
            Err(UartError::Overrun) => {
                ring_len = 0;
            }
            Err(err) => {
                draw_uart_error(&mut oled, err, last_reading);
                let _ = oled.flush().await;
                Timer::after(Duration::from_millis(50)).await;
            }
        }
    }
}

fn draw_uart_error(
    oled: &mut Ssd1306<SharedI2c>,
    err: UartError,
    last_reading: Option<RadarReading>,
) {
    let mut status = LineBuf::<24>::new();
    let _ = write!(status, "UART: {err}");

    match last_reading {
        Some(reading) => {
            draw_dashboard(oled, reading, status.as_str());
            oled.draw_text(8, 3, "check baud/pins");
        }
        None => {
            oled.clear();
            oled.draw_rect(0, 0, 127, 63, true);
            oled.draw_text(8, 1, "LD2410C 24GHz");
            oled.draw_text(8, 3, status.as_str());
            oled.draw_text(8, 5, "check baud/pins");
        }
    }
}

#[entry]
fn main() -> ! {
    hasard_ch32::time_driver::init();

    let i2c = I2c::<I2c1, PB6, PB7>::new(
        PB6::new(),
        PB7::new(),
        I2cConfig::default().frequency(400_000),
    )
    .expect("PB6/PB7 I2C1 pins");

    let bus = BUS.get_or_init(|| Mutex::new(i2c));

    let (_tx, mut rx) = Uart1::new(
        PA9::new(),
        PA10::new(),
        UartConfig::new().baud(UART_BAUD),
    )
    .expect("USART1 PA9/PA10 at 256000 baud")
    .split();

    block_on(run(bus, &mut rx))
}
