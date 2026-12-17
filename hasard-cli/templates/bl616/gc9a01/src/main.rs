#![no_std]
#![no_main]

//! GC9A01 240x240 round LCD on a BL616 (bit-banged SPI).
//!
//! Default wiring (adjust the constants below to your board):
//! - SCLK -> GPIO10, MOSI -> GPIO16, CS -> GPIO12
//! - DC -> GPIO13, RST -> GPIO15, BLK -> 3V3 (or a GPIO output)
//!
//! Draws the Quirky sprite once, then refreshes a "Hello Hasard!!" line and a
//! running counter every 200 ms on the executor.

use embedded_sprites_macro::include_png_as_rgb565_sized;
use hasard_bl61x_hal::gpio::Output;
use hasard_bl61x_hal::pac;
use hasard_bl61x_hal::spi::SoftSpi;
use hasard_bl61x_hal::time_driver::Timer0Driver;
use hasard_executor::Spawner;
use hasard_gc9a01::{Color, Gc9a01};
use hasard_time::Timer;
use hasard_time_driver::time_driver_impl;
use panic_halt as _;

static QUIRKY: (u32, u32, [u16; 4096]) = include_png_as_rgb565_sized!("assets/quirky.png");

// Pads used by this example - adjust to your wiring (any GPIO 0..=45).
// The GC9A01 module needs SCLK, MOSI, CS, DC, RST (and BLK tied high or to
// another output). Bit-banged SPI: works on any pad exposed by the board.
const SCLK_PIN: u8 = 10;
const MOSI_PIN: u8 = 16;
const CS_PIN: u8 = 12;
/// Data/command pad.
const DC_PIN: u8 = 13;
/// Reset pad.
const RST_PIN: u8 = 15;

time_driver_impl!(static TIME_DRIVER: Timer0Driver = Timer0Driver::new());

async fn draw_quirky(display: &mut Gc9a01<SoftSpi, Output, Output>) {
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

    // Bit-banged SPI (any pads); the hardware SPI0 signals are not routed
    // to every pad on all boards.
    let spi = SoftSpi::new(SCLK_PIN, MOSI_PIN, CS_PIN);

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
    let hello = b"Hello Hasard!!";
    loop {
        // Counter under the sprite, refreshed every 200 ms.
        let text = format_u32(counter % 100_000, &mut line);
        let _ = display
            .draw_str(centered_x(text.len()), 196, text, Color::WHITE, Color::BLACK)
            .await;
        let _ = display
            .draw_str(centered_x(hello.len()), 44, hello, Color::GREEN, Color::BLACK)
            .await;
        counter = counter.wrapping_add(1);
        Timer::after_millis(200).await;
    }
}

/// Formats `value` into `buf`, returning the written slice.
const fn text_width(len: usize) -> u16 {
    if len == 0 { 0 } else { (len as u16) * 6 - 1 }
}
const fn centered_x(len: usize) -> u16 {
    240u16.saturating_sub(text_width(len)) / 2
}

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
