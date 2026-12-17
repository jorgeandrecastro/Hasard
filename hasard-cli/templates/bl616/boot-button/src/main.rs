#![no_std]
#![no_main]

//! BOOT button (GPIO2) IRQ demo on BL616DK, state shown on a GC9A01 (SoftSpi).

use embedded_sprites_macro::include_png_as_rgb565_sized;
use hasard_bl61x_hal::gpio::{Input, InterruptMode, Output, Pull};
use hasard_bl61x_hal::pac;
use hasard_bl61x_hal::spi::SoftSpi;
use hasard_bl61x_hal::time_driver::Timer0Driver;
use hasard_executor::Spawner;
use hasard_gc9a01::{Color, Gc9a01};
use hasard_time::Timer;
use hasard_time_driver::time_driver_impl;
use panic_halt as _;

static QUIRKY: (u32, u32, [u16; 4096]) = include_png_as_rgb565_sized!("assets/quirky.png");

// GC9A01 wiring (bit-banged SPI) - adjust to your board.
const SCLK_PIN: u8 = 10;
const MOSI_PIN: u8 = 16;
const CS_PIN: u8 = 12;
const DC_PIN: u8 = 13;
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

#[hasard_executor::main(entry = "hasard_bl61x_hal::entry")]
async fn main(_spawner: Spawner) {
    let peripherals = pac::Peripherals::take().expect("peripherals already taken");
    TIME_DRIVER.init(&peripherals.glb);

    // BOOT button on BL616DK: GPIO2, active-high, pull-down.
    let mut boot = Input::new(2, Pull::Down);

    let spi = SoftSpi::new(SCLK_PIN, MOSI_PIN, CS_PIN);
    let dc = Output::new(DC_PIN, false);
    let rst = Output::new(RST_PIN, true);
    let mut display = Gc9a01::new(spi, dc, rst);

    while display.init().await.is_err() {
        Timer::after_millis(100).await;
    }
    let _ = display.fill_screen(Color::BLACK).await;
    draw_quirky(&mut display).await;
    let _ = display
        .draw_str(28, 16, b"BOOT IRQ test", Color::GREEN, Color::BLACK)
        .await;
    let _ = display
        .draw_str(56, 208, b"RELEASED", Color::WHITE, Color::BLACK)
        .await;

    let mut count: u32 = 0;
    let mut line = [0u8; 16];
    loop {
        boot.wait_for_interrupt(InterruptMode::SyncRisingEdge).await;
        count = count.wrapping_add(1);
        let _ = display
            .draw_str(56, 208, b"PRESSED ", Color::RED, Color::BLACK)
            .await;
        let _ = display
            .draw_str(72, 190, b"n=", Color::WHITE, Color::BLACK)
            .await;
        let text = format_u32(count % 100_000, &mut line);
        let _ = display
            .draw_str(96, 190, text, Color::WHITE, Color::BLACK)
            .await;

        // wait for release (falling edge) before next count
        boot.wait_for_interrupt(InterruptMode::SyncFallingEdge).await;
        let _ = display
            .draw_str(56, 208, b"RELEASED", Color::WHITE, Color::BLACK)
            .await;
    }
}
