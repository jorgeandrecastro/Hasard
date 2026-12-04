#![no_std]
#![no_main]

use core::fmt::{self, Write as _};

use embedded_io_async::Read as _;
use esp_backtrace as _;
use esp_println::println;
use hazard3_esp32_c3_hal as hal;
use hazard3_ssd1306::Ssd1306;
use hazard3_time::{Duration, Timer};
use embedded_io_async::Read as _;

esp_bootloader_esp_idf::esp_app_desc!();

const FRAME_HEADER: [u8; 4] = [0xF4, 0xF3, 0xF2, 0xF1];
const FRAME_TAIL: [u8; 4] = [0xF8, 0xF7, 0xF6, 0xF5];

// UART1 pour le LD2410C (256 000 bauds) — ajuste les broches si besoin
const UART_TX_PIN: u8 = 6;
const UART_RX_PIN: u8 = 21;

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
            TargetState::NoTarget => "Aucun",
            TargetState::Moving => "Mouvement",
            TargetState::Stationary => "Stationnaire",
            TargetState::MovingAndStationary => "Mouv+Stat",
            TargetState::Unknown(_) => "Inconnu",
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
    oled: &mut Ssd1306<hal::i2c::I2c0>,
    reading: RadarReading,
) -> Result<(), &'static str> {
    let mut line_state = LineBuf::<24>::new();
    let _ = write!(line_state, "Etat: {}", reading.state.label());

    let mut line_mov = LineBuf::<24>::new();
    let _ = write!(
        line_mov,
        "Mouv: {}cm {}%",
        reading.moving_dist_cm, reading.moving_energy
    );

    let mut line_stat = LineBuf::<24>::new();
    let _ = write!(
        line_stat,
        "Stat: {}cm {}%",
        reading.stationary_dist_cm, reading.stationary_energy
    );

    oled.clear();
    oled.draw_rect(0, 0, 128, 64, true);
    oled.draw_text(8, 1, "LD2410C 24GHz");
    oled.draw_text(8, 2, line_state.as_str());
    oled.draw_text(8, 4, line_mov.as_str());
    oled.draw_text(8, 5, line_stat.as_str());
    oled.flush()
        .await
        .map_err(|_| "flush failed (possible NACK)")?;
    Ok(())
}

#[hazard3_executor::task]
async fn blink_led() {
    let mut led = hal::gpio::Pin::<8>::new();
    led.set_as_output();

    loop {
        led.set_high();
        Timer::after(Duration::from_millis(500)).await;
        led.set_low();
        Timer::after(Duration::from_millis(500)).await;
    }
}

#[hazard3_executor::main(entry = "esp_riscv_rt::entry")]
async fn main(spawner: hazard3_executor::Spawner) {
    let _peripherals = esp_hal::init(esp_hal::Config::default());
    hal::time_driver::init();

    spawner.spawn(blink_led().expect("spawn blink_led task"));

    let i2c = hal::i2c::I2c0::new(
        5,
        4,
        hal::i2c::Config::default().frequency(100_000),
    )
    .expect("I2C pin configuration is valid");

    let mut oled = Ssd1306::new(i2c, 0x3C);
    if oled.init().await.is_err() {
        println!("SSD1306 init failed (possible NACK)");
    } else {
        oled.clear();
        oled.draw_rect(0, 0, 128, 64, true);
        oled.draw_text(8, 1, "LD2410C 24GHz");
        oled.draw_text(8, 3, "En attente...");
        let _ = oled.flush().await;
    }

    let uart_cfg = hal::uart::Config::new()
        .baud(256_000)
        .rx_idle_timeout(4)
        .rx_full_threshold(32);

    let (_tx, mut rx) = hal::uart::Uart1::new(UART_TX_PIN, UART_RX_PIN, uart_cfg)
        .expect("UART1 pin/baud configuration is valid")
        .split();

    let mut ring = [0_u8; 256];
    let mut ring_len = 0_usize;
    let mut chunk = [0_u8; 64];
    let mut last_reading: Option<RadarReading> = None;

    loop {
        match rx.read(&mut chunk).await {
            Ok(0) => {}
            Ok(n) => {
                if ring_len + n > ring.len() {
                    ring_len = 0;
                }
                ring[ring_len..ring_len + n].copy_from_slice(&chunk[..n]);
                ring_len += n;

                drain_frames(&mut ring, &mut ring_len, |reading| {
                    last_reading = Some(reading);
                });

                if let Some(reading) = last_reading {
                    match render_radar(&mut oled, reading).await {
                        Ok(()) => {
                            println!(
                                "LD2410C {:?} | mouv={}cm ({}) | stat={}cm ({})",
                                reading.state,
                                reading.moving_dist_cm,
                                reading.moving_energy,
                                reading.stationary_dist_cm,
                                reading.stationary_energy
                            );
                        }
                        Err(err) => {
                            println!("SSD1306 error: {}", err);
                        }
                    }
                }
            }
            Err(err) => {
                println!("UART1 read error: {}", err);
                Timer::after(Duration::from_millis(50)).await;
            }
        }
    }
}