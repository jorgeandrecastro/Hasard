#![no_std]
#![no_main]

use embedded_hal_async::i2c::I2c;
use embedded_sprites_macro::include_png_as_rgb565_sized;
use esp_backtrace as _;
use esp_println::println;
use hazard3_esp32_c3_hal as hal;
use hazard3_ssd1306::Ssd1306;
use hazard3_ssd1306_sprites::{SpriteConfig, SpriteDrawExt, convert_rgb565};
use hazard3_time::{Duration, Timer};

esp_bootloader_esp_idf::esp_app_desc!();

static QUIRKY: (u32, u32, [u16; 4096]) = include_png_as_rgb565_sized!("assets/quirky.png");
const QUIRKY_BUF_LEN: usize = 64_usize.div_ceil(8) * 64;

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

#[hazard3_executor::main(entry = "esp_riscv_rt::entry")]
async fn main(spawner: hazard3_executor::Spawner) {
    let _peripherals = esp_hal::init(esp_hal::Config::default());
    hal::time_driver::init();
    spawner.spawn(blink_led().expect("spawn blink_led task"));

    let i2c = hal::i2c::I2c0::new(5, 4, hal::i2c::Config::default().frequency(100_000))
        .expect("I2C pin configuration is valid");
    let mut oled = Ssd1306::new(i2c, 0x3C);
    if let Err(err) = oled.init().await {
        println!("SSD1306 init error: {:?}", err);
    } else if let Err(err) = draw_quirky(&mut oled).await {
        println!("SSD1306 draw error: {:?}", err);
    }

    loop {
        Timer::after(Duration::from_secs(1)).await;
    }
}
