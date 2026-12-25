#![no_std]
#![no_main]

//! Quirky on a 240x320 ST7789V TFT over SPI0, GD32VW553 (async executor
//! template, mirroring the Pico/flash ST7789V usage).

use core::fmt::Write as _;

use embedded_hal::digital::OutputPin;
use embedded_hal::spi::MODE_0;
use embedded_sprites_macro::include_png_as_rgb565_sized;
use hasard_gd32vw553_hal::gpio::{Output, Pin, PORT_A, PORT_B, PORT_C};
use hasard_gd32vw553_hal::pac;
use hasard_gd32vw553_hal::spi::{Config as SpiConfig, ExclusiveDevice, Spi};
use hasard_gd32vw553_hal::time_driver::SysTimerDriver;
use hasard_executor::Spawner;
use hasard_st7789v::{Color, St7789v};
use hasard_time::Timer;
use hasard_time_driver::time_driver_impl;
use panic_halt as _;

static QUIRKY: (u32, u32, [u16; 4096]) = include_png_as_rgb565_sized!("assets/quirky.png");

/// Assumed SPI/SysTimer input clock: the reset-default IRC16M. Adjust to
/// your clock tree if you reconfigure RCU.
const INPUT_CLOCK_HZ: u32 = 16_000_000;

time_driver_impl!(static TIME_DRIVER: SysTimerDriver = SysTimerDriver::new());

/// Concrete display type for the executor task (task fns must not
/// be generic): SPI0 + CS on PA4, DC on PB0, RST(RES) on PB11.
type Display =
    St7789v<ExclusiveDevice<Spi, Output<PORT_A, 4>>, Output<PORT_B, 0>, Output<PORT_B, 11>>;

#[hasard_executor::task]
async fn display_task(mut display: Display, mut led: Output<PORT_C, 13>) {
    while display.init().await.is_err() {
        Timer::after_millis(100).await;
    }
    let _ = display.fill_screen(Color::BLACK).await;

    let (width, height, pixels) = &QUIRKY;
    let x = (240 - *width as u16) / 2;
    let y = (320 - *height as u16) / 2;
    let _ = display
        .blit_u16(x, y, x + *width as u16 - 1, y + *height as u16 - 1, pixels)
        .await;
    let _ = display
        .draw_str(20, 210, b"Hello Hasard!!", Color::WHITE, Color::BLACK)
        .await;

    let mut counter: u32 = 0;
    let mut line = heapless::String::<24>::new();
    loop {
        if counter % 2 == 0 {
            let _ = led.set_high();
        } else {
            let _ = led.set_low();
        }
        line.clear();
        let _ = write!(&mut line, "n={}", counter);
        // fill_rect takes inclusive end coordinates (x1 = x + w - 1).
        let _ = display.fill_rect(80, 270, 179, 289, Color::BLACK).await;
        let _ = display
            .draw_str(80, 270, line.as_bytes(), Color::WHITE, Color::BLACK)
            .await;
        counter = counter.wrapping_add(1);
        Timer::after_millis(500).await;
    }
}

#[hasard_executor::main(entry = "hasard_gd32vw553_hal::entry")]
async fn main(spawner: Spawner) {
    let per = pac::Peripherals::take().expect("peripherals already taken");
    TIME_DRIVER.init();

    // SPI0 clock (APB2). GPIOA/GPIOB/GPIOC clocks are enabled by pin conversions.
    per.rcu.apb2en().modify(|_r, w| w.spien().set_bit());

    // SPI0: PA5 = SCK, PA7 = MOSI, alternate function 5 (SPL example pins;
    // MISO/PA6 is not needed by the display and stays unconfigured).
    let _sck = Pin::<PORT_A, 5>::new().into_alternate_function(5);
    let _mosi = Pin::<PORT_A, 7>::new().into_alternate_function(5);

    // DMA TX+RX (SPI0 TX=CH3 RX=CH2 SUBPERI3): continuous, SRAM-only DMA
    // (flash-resident buffers fall back to CPU). Avoids RX overrun/banding.
    let spi = Spi::new(per.spi, SpiConfig::new(MODE_0, 8_000_000, INPUT_CLOCK_HZ))
        .with_tx_dma(3, 2, 3);

    // Example control wiring (see README): CS=PA4, DC=PB0, RES=PB11.
    let mut cs = Pin::<PORT_A, 4>::new().into_output(true);
    let dc = Pin::<PORT_B, 0>::new().into_output(false);
    let rst = Pin::<PORT_B, 11>::new().into_output(true);
    let _ = cs.set_high();

    let dev = ExclusiveDevice::new(spi, cs);
    let display = St7789v::new(dev, dc, rst);

    // Onboard LED on PC13 (change the pin if your board wires it elsewhere).
    let led = Pin::<PORT_C, 13>::new().into_output(false);

    spawner.spawn(display_task(display, led).expect("failed to create display task"));
}
