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

/// Glyphe 5x7 (chaque u8 représente une colonne de 7 bits, bit 0 = haut).
fn glyph_5x7(c: u8) -> [u8; 5] {
    match c.to_ascii_lowercase() {
        b'a' => [0x7E, 0x11, 0x11, 0x11, 0x7E],
        b'c' => [0x3E, 0x41, 0x41, 0x41, 0x22],
        b'd' => [0x7F, 0x41, 0x41, 0x22, 0x1C],
        b'e' => [0x7F, 0x49, 0x49, 0x49, 0x41],
        b'f' => [0x7F, 0x09, 0x09, 0x09, 0x01],
        b'g' => [0x3E, 0x41, 0x49, 0x49, 0x7A],
        b'h' => [0x7F, 0x08, 0x08, 0x08, 0x7F],
        b'i' => [0x00, 0x41, 0x7F, 0x41, 0x00],
        b'k' => [0x7F, 0x08, 0x14, 0x22, 0x41],
        b'm' => [0x7F, 0x02, 0x0C, 0x02, 0x7F],
        b'n' => [0x7F, 0x04, 0x08, 0x10, 0x7F],
        b'o' => [0x3E, 0x41, 0x41, 0x41, 0x3E],
        b'r' => [0x7F, 0x09, 0x19, 0x29, 0x46],
        b's' => [0x46, 0x49, 0x49, 0x49, 0x31],
        b't' => [0x01, 0x01, 0x7F, 0x01, 0x01],
        b'u' => [0x3F, 0x40, 0x40, 0x40, 0x3F],
        b'x' => [0x63, 0x14, 0x08, 0x14, 0x63],
        b'y' => [0x07, 0x08, 0x70, 0x08, 0x07],
        b'z' => [0x61, 0x51, 0x49, 0x45, 0x43],
        b'3' => [0x22, 0x41, 0x49, 0x49, 0x36],
        b' ' => [0x00, 0x00, 0x00, 0x00, 0x00],
        _ => [0x7F, 0x41, 0x41, 0x41, 0x7F],
    }
}

/// Dessine un texte sur plusieurs lignes dans un buffer RGB565 fixe via le PIO.
fn draw_text_pio<const W: usize, const H: usize>(
    display: &mut PioSt7789v<'_, PIO0, 1>,
    x0: u16,
    y0: u16,
    text: &str,
    fg: u16,
    bg: u16,
) {
    const MAX_PIXELS: usize = 240 * 48;
    assert!(W * H <= MAX_PIXELS);
    let mut buf = [bg; MAX_PIXELS];
    let slice = &mut buf[..W * H];

    let char_w = 6usize; // 5 px + 1 px d'espacement
    let line_h = 10usize; // 7 px + 3 px d'interligne
    let max_chars_per_line = (W / char_w).max(1);

    let mut cursor_x = 0usize;
    let mut cursor_y = 0usize;

    for word in text.split(' ') {
        let word_len = word.chars().count();
        let needed = if cursor_x == 0 { word_len } else { word_len + 1 };

        if cursor_x + needed > max_chars_per_line {
            cursor_x = 0;
            cursor_y += line_h;
            if cursor_y + 7 > H {
                break;
            }
        }

        if cursor_x > 0 {
            cursor_x += 1;
        }

        for b in word.bytes() {
            let g = glyph_5x7(b);
            for (col, &bits) in g.iter().enumerate() {
                for row in 0..7usize {
                    if (bits & (1 << row)) != 0 {
                        let px = cursor_x * char_w + col;
                        let py = cursor_y + row;
                        if px < W && py < H {
                            slice[py * W + px] = fg;
                        }
                    }
                }
            }
            cursor_x += 1;
        }
    }

    display.write_pixels(x0, y0, x0 + (W as u16) - 1, y0 + (H as u16) - 1, slice);
}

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

    // One PIO block shared by the display (SM1) and the CYW43 bus (SM0).
    let mut pio = Pio::new(p.PIO0, Irqs);

    // ---- ST7789V on PIO0 / SM1 -------------------------------------------
    let lcd_program = PioSt7789vProgram::new(&mut pio.common);
    let mut display = PioSt7789v::new(
        &mut pio.common,
        pio.sm1,
        p.PIN_18,                                 // SCK
        p.PIN_19,                                 // MOSI (DIN)
        Output::new(p.PIN_16, Level::Low),        // DC
        Output::new(p.PIN_20, Level::High),       // CS
        Some(Output::new(p.PIN_17, Level::High)), // RST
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

    let text_y = (y + h + 8).min(320 - 32);
    draw_text_pio::<240, 30>(
        &mut display,
        0,
        text_y,
        WELCOME_MSG,
        0x07E0, // vert RGB565
        0x0000, // noir
    );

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