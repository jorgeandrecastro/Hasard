#![no_std]
#![no_main]

use embedded_hal_async::i2c::I2c;
use embedded_sprites_macro::include_png_as_rgb565_sized;
use hazard3_executor::Spawner;
use hazard3_rp as hal;
use hazard3_rp::bind_interrupts;
use hazard3_rp::gpio::{Level, Output};
use hazard3_rp::i2c;
use hazard3_rp::peripherals::I2C0;
use hazard3_rp::time::Hertz;
use hazard3_ssd1306::Ssd1306;
use hazard3_ssd1306_sprites::{SpriteConfig, SpriteDrawExt, convert_rgb565};
use hazard3_time::{Duration, Timer};
use panic_halt as _;
use rp2350_riscv_linker as _;

static QUIRKY: (u32, u32, [u16; 4096]) = include_png_as_rgb565_sized!("assets/quirky.png");
const QUIRKY_BUF_LEN: usize = 64_usize.div_ceil(8) * 64;

bind_interrupts!(struct Irqs {
    I2C0_IRQ => i2c::InterruptHandler<I2C0>;
});

#[hazard3_executor::task]
async fn blink_led(mut led: Output<'static>) {
    loop {
        led.set_high();
        Timer::after(Duration::from_millis(500)).await;
        led.set_low();
        Timer::after(Duration::from_millis(500)).await;
    }
}

async fn draw_quirky<I: I2c>(oled: &mut Ssd1306<I>) -> Result<(), I::Error> {
    let (width, height, pixels) = &QUIRKY;
    let mut bits = [0u8; QUIRKY_BUF_LEN];
    let mut mask = [0u8; QUIRKY_BUF_LEN];
    let sprite = convert_rgb565(
        pixels,
        *width as usize,
        *height as usize,
        &mut bits,
        &mut mask,
        SpriteConfig {
            threshold: 128,
            invert: false,
            chroma_key: None,
        },
    )
    .expect("Quirky sprite buffers are too small");

    oled.clear();
    oled.draw_sprite(&sprite, 32, 0);
    oled.flush().await
}

#[hazard3_executor::main(entry = "riscv_rt::entry")]
async fn main(spawner: Spawner) {
    let p = hal::init(Default::default());

    spawner.spawn(blink_led(Output::new(p.PIN_25, Level::Low)).expect("spawn blink_led task"));

    let mut config = i2c::Config::default();
    config.frequency = Hertz(400_000);
    let i2c = i2c::I2c::new(p.I2C0, p.PIN_5, p.PIN_4, Irqs, config);

    let mut oled = Ssd1306::new(i2c, 0x3C);

    oled.init().await.expect("SSD1306 initialization");
    draw_quirky(&mut oled).await.expect("draw Quirky");

    loop {
        Timer::after(Duration::from_secs(1)).await;
    }
}