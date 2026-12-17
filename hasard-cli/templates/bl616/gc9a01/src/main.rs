#![no_std]
#![no_main]

//! GC9A01 240x240 round LCD on a BL616 (SPI0).
//!
//! Default wiring (BL616DK / SPI0):
//! - SCLK -> GPIO3, MOSI -> GPIO1, CS -> GPIO2 (driven by the SPI driver)
//! - DC -> GPIO4, RST -> GPIO5, BLK -> 3V3 (or a GPIO output)
//!
//! Draws the Quirky sprite once, then refreshes a "Hello Hasard!!" line and a
//! running counter every 200 ms on the executor.

use embedded_sprites_macro::include_png_as_rgb565_sized;
use hasard_bl61x_hal::gpio::Output;
use hasard_bl61x_hal::pac;
use hasard_bl61x_hal::spi::{Config as SpiConfig, Spi0};
use hasard_bl61x_hal::time::mhz;
use hasard_bl61x_hal::time_driver::Timer0Driver;
use hasard_executor::Spawner;
use hasard_gc9a01::{Color, Gc9a01};
use hasard_time::Timer;
use hasard_time_driver::time_driver_impl;
use panic_halt as _;

static QUIRKY: (u32, u32, [u16; 4096]) = include_png_as_rgb565_sized!("assets/quirky.png");

// SPI0 default pins (BL616DK). Adjust to your wiring if needed.
const SCLK_PIN: u8 = hasard_bl61x_hal::spi::SPI0_SCLK_PIN;
const MOSI_PIN: u8 = hasard_bl61x_hal::spi::SPI0_MOSI_PIN;
const CS_PIN: u8 = hasard_bl61x_hal::spi::SPI0_CS_PIN;
/// Data/command pad.
const DC_PIN: u8 = 4;
/// Reset pad.
const RST_PIN: u8 = 5;
/// XCLK/XTAL frequency (adjust to your board).
const XTAL_HZ: u32 = 40_000_000;

time_driver_impl!(static TIME_DRIVER: Timer0Driver = Timer0Driver::new());

async fn draw_quirky(display: &mut Gc9a01<Spi0, Output, Output>) {
    let (width, height, pixels) = &QUIRKY;
    let x0 = ((240 - *width) / 2) as u16;
    let y0 = ((240 - *height) / 2) as u16;
    for (i, pixel) in pixels.iter().enumerate() {
        let x = x0 + (i as u32 % *width) as u16;
        let y = y0 + (i as u32 / *width) as u16;
        let _ = display.draw_pixel(x, y, Color(*pixel)).await;
    }
}

#[hasard_executor::main(entry = "hasard_bl61x_hal::entry")]
async fn main(_spawner: Spawner) {
    let peripherals = pac::Peripherals::take().expect("peripherals already taken");
    TIME_DRIVER.init(&peripherals.glb);

    let spi = Spi0::new(
        peripherals.spi0,
        peripherals.glb,
        SpiConfig::new(mhz(XTAL_HZ / 1_000_000)).pins(SCLK_PIN, MOSI_PIN, 0, CS_PIN),
    )
    .expect("SPI0 configuration is valid");

    let dc = Output::new(DC_PIN, false);
    let rst = Output::new(RST_PIN, true);
    let mut display = Gc9a01::new(spi, dc, rst);

    while display.init().await.is_err() {
        Timer::after_millis(100).await;
    }

    // Bring-up visibility test: full-screen colors (works even if text or
    // sprite drawing is broken).
    let _ = display.fill_screen(Color::RED).await;
    Timer::after_millis(1_000).await;
    let _ = display.fill_screen(Color::GREEN).await;
    Timer::after_millis(1_000).await;
    let _ = display.fill_screen(Color::BLUE).await;
    Timer::after_millis(1_000).await;

    let _ = display.fill_screen(Color::BLACK).await;
    draw_quirky(&mut display).await;

    let mut counter: u32 = 0;
    let mut line = [0u8; 16];
    loop {
        // Counter under the sprite, refreshed every 200 ms.
        let text = format_u32(counter % 100_000, &mut line);
        let _ = display
            .draw_str(96, 208, text, Color::WHITE, Color::BLACK)
            .await;
        let _ = display
            .draw_str(48, 16, b"Hello Hasard!!", Color::GREEN, Color::BLACK)
            .await;
        counter = counter.wrapping_add(1);
        Timer::after_millis(200).await;
    }
}

/// Formats `value` into `buf`, returning the written slice.
fn format_u32(value: u32, buf: &mut [u8; 16]) -> &[u8] {
    let mut digits = [0u8; 10];
    let mut n = value;
    let mut len = 0;
    loop {
        digits[len] = b'0' + (n % 10) as u8;
        len += 1;
        n /= 10;
        if n == 0 {
            break;
        }
    }
    for i in 0..len {
        buf[i] = digits[len - 1 - i];
    }
    &buf[..len]
}
