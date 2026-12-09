#![no_std]
#![no_main]

use cyw43_setup::{CLM, FW, NVRAM};
use embedded_hal_bus::spi::ExclusiveDevice;
use embedded_sprites_macro::include_png_as_rgb565_sized;
use hasard_cyw43_pio::{PioSpi, RM2_CLOCK_DIVIDER};
use hasard_executor::Spawner;
use hasard_rp::bind_interrupts;
use hasard_rp::dma;
use hasard_rp::gpio::{Level, Output};
use hasard_rp::peripherals::{DMA_CH0, DMA_CH1, DMA_CH2, PIO0};
use hasard_rp::pio::{InterruptHandler, Pio};
use hasard_rp::spi::{Config, Spi};
use hasard_rp::time::Hertz;
use hasard_st7789v::{Color, St7789v};
use hasard_time::{Delay, Duration, Timer};
use panic_halt as _;
use rp2350_riscv_linker as _;
use static_cell::StaticCell;

static QUIRKY: (u32, u32, [u16; 4096]) = include_png_as_rgb565_sized!("assets/quirky.png");

bind_interrupts!(struct Irqs {
    PIO0_IRQ_0 => InterruptHandler<PIO0>;
    DMA_IRQ_0 => dma::InterruptHandler<DMA_CH0>, dma::InterruptHandler<DMA_CH1>, dma::InterruptHandler<DMA_CH2>;
});

#[hasard_executor::task]
async fn cyw43_task(
    runner: hasard_cyw43::Runner<
        'static,
        hasard_cyw43::SpiBus<Output<'static>, PioSpi<'static, PIO0, 0>>,
        hasard_cyw43::Cyw43439,
    >,
) -> ! {
    runner.run().await
}

#[hasard_executor::main]
async fn main(spawner: Spawner) {
    let p = hasard_rp::init(Default::default());

    let mut config = Config::default();
    config.frequency = Hertz(10_000_000);
    let spi = Spi::new_txonly(p.SPI0, p.PIN_18, p.PIN_19, p.DMA_CH2, Irqs, config).expect("display SPI configuration");
    let cs = Output::new(p.PIN_20, Level::High);
    let dc = Output::new(p.PIN_16, Level::Low);
    let reset = Output::new(p.PIN_17, Level::High);
    let spi = ExclusiveDevice::new(spi, cs, Delay).expect("display chip select");
    let mut display = St7789v::new(spi, dc, reset);
    display.init().await.expect("ST7789V initialization");
    display.fill_screen(Color::BLACK).await.expect("clear display");
    let (width, height, pixels) = &QUIRKY;
    let x = (240 - *width as u16) / 2;
    let y = (320 - *height as u16) / 2;
    display
        .blit_u16(x, y, x + *width as u16 - 1, y + *height as u16 - 1, pixels)
        .await
        .expect("draw Quirky");

    let power = Output::new(p.PIN_23, Level::Low);
    let cs = Output::new(p.PIN_25, Level::High);
    let mut pio = Pio::new(p.PIO0, Irqs);
    let spi = PioSpi::new(
        &mut pio.common,
        pio.sm0,
        RM2_CLOCK_DIVIDER,
        pio.irq0,
        cs,
        p.PIN_24,
        p.PIN_29,
        dma::Channel::new(p.DMA_CH0, Irqs),
        dma::Channel::new(p.DMA_CH1, Irqs),
    );
    static STATE: StaticCell<hasard_cyw43::State> = StaticCell::new();
    let (_, mut control, runner) =
        hasard_cyw43::new(STATE.init(hasard_cyw43::State::new()), power, spi, &FW, &NVRAM).await;
    spawner.spawn(cyw43_task(runner).expect("create CYW43 task"));
    control.init(CLM, hasard_cyw43::Config::default()).await;

    loop {
        control.gpio_set(0, true).await;
        Timer::after(Duration::from_millis(500)).await;
        control.gpio_set(0, false).await;
        Timer::after(Duration::from_millis(500)).await;
    }
}
