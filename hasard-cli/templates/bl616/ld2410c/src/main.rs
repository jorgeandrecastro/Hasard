#![no_std]
#![no_main]

//! LD2410C 24 GHz human-presence radar on UART0, results on an SSD1306 OLED.
//!
//! Wiring (BL616DK): radar TX -> GPIO22 (UART0 RX), radar RX -> GPIO21
//! (UART0 TX), OLED SCL -> GPIO14, SDA -> GPIO11. The radar streams frames
//! at 256000 baud; the OLED is refreshed whenever a frame is parsed.

use core::fmt::{self, Write as _};

use hasard_bl61x_hal::i2c::{Config as I2cConfig, I2c0};
use hasard_bl61x_hal::time::{khz, mhz};
use hasard_bl61x_hal::time_driver::Timer0Driver;
use hasard_bl61x_hal::uart::{Config as UartConfig, Uart0};
use hasard_bl61x_hal::pac;
use hasard_executor::Spawner;
use hasard_ssd1306::Ssd1306;
use hasard_time::Timer;
use hasard_time_driver::time_driver_impl;
use panic_halt as _;

const FRAME_HEADER: [u8; 4] = [0xF4, 0xF3, 0xF2, 0xF1];
const FRAME_TAIL: [u8; 4] = [0xF8, 0xF7, 0xF6, 0xF5];

/// LD2410C baud rate (factory default of the radar's UART output).
const RADAR_BAUD: u32 = 256_000;

time_driver_impl!(static TIME_DRIVER: Timer0Driver = Timer0Driver::new());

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
        Self {
            buf: [0; N],
            len: 0,
        }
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
    if payload[0] != 0x02 || payload[1] != 0xAA {
        return None;
    }

    let state = match payload[2] {
        0x00 => TargetState::NoTarget,
        0x01 => TargetState::Moving,
        0x02 => TargetState::Stationary,
        0x03 => TargetState::MovingAndStationary,
        other => TargetState::Unknown(other),
    };

    let moving_dist_cm = u16::from_le_bytes([payload[3], payload[4]]);
    let moving_energy = payload[5];
    let stationary_dist_cm = u16::from_le_bytes([payload[6], payload[7]]);
    let stationary_energy = if payload.len() > 8 { payload[8] } else { 0 };

    Some(RadarReading {
        state,
        moving_dist_cm,
        moving_energy,
        stationary_dist_cm,
        stationary_energy,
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

async fn render_radar(
    oled: &mut Ssd1306<I2c0>,
    reading: RadarReading,
) -> Result<(), hasard_bl61x_hal::i2c::Error> {
    let mut line_state = LineBuf::<24>::new();
    let _ = write!(line_state, "State: {}", reading.state.label());

    let mut line_mov = LineBuf::<24>::new();
    let _ = write!(
        line_mov,
        "Move: {}cm {}%",
        reading.moving_dist_cm, reading.moving_energy
    );

    let mut line_stat = LineBuf::<24>::new();
    let _ = write!(
        line_stat,
        "Still: {}cm {}%",
        reading.stationary_dist_cm, reading.stationary_energy
    );

    oled.clear();
    oled.draw_rect(0, 0, 128, 64, true);
    oled.draw_text(8, 1, "LD2410C 24GHz");
    oled.draw_text(8, 2, line_state.as_str());
    oled.draw_text(8, 4, line_mov.as_str());
    oled.draw_text(8, 5, line_stat.as_str());
    oled.flush().await
}

#[hasard_executor::main(entry = "hasard_bl61x_hal::entry")]
async fn main(_spawner: Spawner) {
    let peripherals = pac::Peripherals::take().expect("peripherals already taken");
    TIME_DRIVER.init(&peripherals.glb);

    let i2c = I2c0::new(
        peripherals.i2c0,
        peripherals.glb,
        I2cConfig::new(mhz(40)).frequency(khz(100)),
    )
    .expect("I2C0 configuration is valid");
    let mut oled = Ssd1306::new(i2c, 0x3C);
    while oled.init().await.is_err() {
        Timer::after_millis(100).await;
    }
    oled.clear();
    oled.draw_text(8, 3, "Waiting...");
    let _ = oled.flush().await;

    // UART0: the radar's TX goes to our RX pad and vice versa. The GLB is
    // shared with the I2C driver above (single core: both only configure
    // their own registers).
    let mut uart = Uart0::new(
        peripherals.uart0,
        unsafe { pac::Glb::steal() },
        UartConfig::new(mhz(40)).baudrate(RADAR_BAUD),
    )
    .expect("UART0 configuration is valid");

    let mut ring = [0u8; 256];
    let mut ring_len = 0usize;
    let mut chunk = [0u8; 64];

    loop {
        match uart.read_async(&mut chunk).await {
            Ok(0) | Err(_) => {}
            Ok(n) => {
                if ring_len + n > ring.len() {
                    ring_len = 0;
                }
                ring[ring_len..ring_len + n].copy_from_slice(&chunk[..n]);
                ring_len += n;
                let mut last = None;
                drain_frames(&mut ring, &mut ring_len, |reading| last = Some(reading));
                if let Some(reading) = last {
                    let _ = render_radar(&mut oled, reading).await;
                }
            }
        }
    }
}
