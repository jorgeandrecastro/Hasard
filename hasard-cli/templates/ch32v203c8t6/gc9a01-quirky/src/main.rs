#![no_std]
#![no_main]

use core::fmt::Write;
use core::future::Future;
use core::pin::pin;
use core::task::{Context, Poll, Waker};

use embedded_sprites_macro::include_png_as_rgb565_sized;
use hasard_ch32::gpio::{self, Level, Mode, Speed};
use hasard_ch32::spi::{Config as SpiConfig, ExclusiveDevice, Spi};
use hasard_ch32::{self as hal, time_driver};
use hasard_gc9a01::{Color, Gc9a01};
use hasard_time::Timer;
use panic_halt as _;

static QUIRKY: (u32, u32, [u16; 4096]) = include_png_as_rgb565_sized!("assets/quirky.png");

const CS_PORT: u8 = 0;  const CS_PIN: u8 = 4;
const DC_PORT: u8 = 0;  const DC_PIN: u8 = 3;
const RST_PORT: u8 = 0; const RST_PIN: u8 = 2;
// LED on PA15 (active-low on this board; worked with button test)
const LED_PORT: u8 = 0;
const LED_PIN: u8 = 15;
const LED_ACTIVE_LOW: bool = true;

fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    loop { if let Poll::Ready(output) = future.as_mut().poll(&mut context) { return output; } core::hint::spin_loop(); }
}

async fn draw_quirky<SPI, DC, RST>(display: &mut Gc9a01<SPI, DC, RST>)
where
    SPI: embedded_hal_async::spi::SpiDevice<u8>,
    DC: embedded_hal::digital::OutputPin<Error = core::convert::Infallible>,
    RST: embedded_hal::digital::OutputPin<Error = core::convert::Infallible>,
{
    let (width, height, pixels) = &QUIRKY;
    let x0 = ((240 - *width) / 2) as u16;
    let y0 = ((240 - *height) / 2) as u16;
    for (i, pixel) in pixels.iter().enumerate() {
        let x = x0 + (i as u32 % *width) as u16;
        let y = y0 + (i as u32 / *width) as u16;
        let _ = display.draw_pixel(x, y, Color(*pixel)).await;
    }
}

async fn run() -> ! {
    // Free PA15 from JTAG (keep SWD). Needed on some CH32V203 boards.
    hal::rcc::enable_afio();
    unsafe {
        let pcfr1 = 0x4001_0004u32 as *mut u32;
        let mut v = core::ptr::read_volatile(pcfr1);
        v &= !(0b111 << 24);
        v |= 0b010 << 24; // JTAG-DP disabled, SW-DP enabled
        core::ptr::write_volatile(pcfr1, v);
    }

    let mut led = gpio::Pin::<LED_PORT, LED_PIN>::new();
    led.configure(Mode::Output(Speed::Mhz2));
    led.set_level(Level::High); // off (active-low)

    let spi = Spi::new_spi1(hal::gpio::PA5::new(), hal::gpio::PA6::new(), hal::gpio::PA7::new(), SpiConfig::default());
    let mut cs = gpio::Pin::<CS_PORT, CS_PIN>::new(); cs.configure(Mode::Output(Speed::Mhz50)); cs.set_high();
    let mut dc = gpio::Pin::<DC_PORT, DC_PIN>::new(); dc.configure(Mode::Output(Speed::Mhz50));
    let mut rst = gpio::Pin::<RST_PORT, RST_PIN>::new(); rst.configure(Mode::Output(Speed::Mhz50)); rst.set_high();

    let dev = ExclusiveDevice::new(spi, cs);
    let mut display = Gc9a01::new(dev, dc, rst);

    while display.init().await.is_err() {
        Timer::after_millis(100).await;
    }
    let _ = display.fill_screen(Color::BLACK).await;
    draw_quirky(&mut display).await;
    let _ = display.draw_str(20, 180, b"Hello Hasard!!", Color::WHITE, Color::BLACK).await;

    let mut counter: u32 = 0;
    let mut line = heapless::String::<24>::new();
    loop {
        let on = counter % 2 == 0;
        let high = if LED_ACTIVE_LOW { !on } else { on };
        led.set_level(if high { Level::High } else { Level::Low });

        line.clear();
        let _ = write!(&mut line, "n={}", counter);
        let _ = display.fill_rect(80, 210, 100, 20, Color::BLACK).await;
        let _ = display.draw_str(80, 210, line.as_bytes(), Color::WHITE, Color::BLACK).await;
        counter = counter.wrapping_add(1);
        Timer::after_millis(500).await;
    }
}

#[hal::entry]
fn main() -> ! {
    time_driver::init();
    block_on(run())
}
