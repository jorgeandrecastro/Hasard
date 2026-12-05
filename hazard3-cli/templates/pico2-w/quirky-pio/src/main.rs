#![no_std]
#![no_main]

use cyw43_setup::{CLM, FW, NVRAM};
use embedded_sprites_macro::include_png_as_rgb565_sized;
use hazard3_cyw43_pio::{PioSpi, RM2_CLOCK_DIVIDER};
use hazard3_executor::Spawner;
use hazard3_rp::bind_interrupts;
use hazard3_rp::dma;
use hazard3_rp::gpio::{Level, Output};
use hazard3_rp::peripherals::{DMA_CH0, DMA_CH1, PIO0};
use hazard3_rp::pio::{InterruptHandler, Pio};
use hazard3_rp::pio_programs::st7789v::{DisplayConfig, PioSt7789v, PioSt7789vProgram};
use hazard3_time::{Duration, Timer};
use panic_halt as _;
use rp2350_riscv_linker as _;
use static_cell::StaticCell;

static QUIRKY: (u32, u32, [u16; 4096]) = include_png_as_rgb565_sized!("assets/quirky.png");
const WELCOME_MSG: &str = "thanks for using the hazard3 async ecosystem";

// DMA_CH0 / DMA_CH1: CYW43 TX/RX. The display uses the PIO FIFO directly (no DMA).
bind_interrupts!(struct Irqs {
    PIO0_IRQ_0 => InterruptHandler<PIO0>;
    DMA_IRQ_0 => dma::InterruptHandler<DMA_CH0>, dma::InterruptHandler<DMA_CH1>;
});

#[hazard3_executor::task]
async fn cyw43_task(
    runner: hazard3_cyw43::Runner<
        'static,
        hazard3_cyw43::SpiBus<Output<'static>, PioSpi<'static, PIO0, 0>>,
        hazard3_cyw43::Cyw43439,
    >,
) -> ! {
    runner.run().await
}

#[hazard3_executor::main]
async fn main(spawner: Spawner) {
    let p = hazard3_rp::init(Default::default());

    // thanks for using the hazard3 async ecosystem
    let _msg = WELCOME_MSG;

    // One PIO block shared by the display (SM1) and the CYW43 bus (SM0).
    let mut pio = Pio::new(p.PIO0, Irqs);

    // ---- ST7789V on PIO0 / SM1 -------------------------------------------
    let lcd_program = PioSt7789vProgram::new(&mut pio.common);
    let mut display = PioSt7789v::new(
        &mut pio.common,
        pio.sm1,
        p.PIN_18,                                  // SCK
        p.PIN_19,                                  // MOSI (DIN)
        Output::new(p.PIN_16, Level::Low),         // DC
        Output::new(p.PIN_20, Level::High),        // CS
        Some(Output::new(p.PIN_17, Level::High)),  // RST
        &lcd_program,
        DisplayConfig::rect_240x320(),
        10_000_000,
    );
    display.init().await;
    display.fill_screen(0x0000); // black

    let (width, height, pixels) = &QUIRKY;
    let (w, h) = (*width as u16, *height as u16);
    let x = (240 - w) / 2;
    let y = (320 - h) / 2;
    display.write_pixels(x, y, x + w - 1, y + h - 1, pixels);

    // ---- CYW43 on PIO0 / SM0 ---------------------------------------------
    let power = Output::new(p.PIN_23, Level::Low);
    let cs = Output::new(p.PIN_25, Level::High);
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
    static STATE: StaticCell<hazard3_cyw43::State> = StaticCell::new();
    let (_, mut control, runner) =
        hazard3_cyw43::new(STATE.init(hazard3_cyw43::State::new()), power, spi, &FW, &NVRAM).await;
    spawner.spawn(cyw43_task(runner).expect("create CYW43 task"));
    control.init(CLM, hazard3_cyw43::Config::default()).await;

    loop {
        control.gpio_set(0, true).await;
        Timer::after(Duration::from_millis(500)).await;
        control.gpio_set(0, false).await;
        Timer::after(Duration::from_millis(500)).await;
    }
}