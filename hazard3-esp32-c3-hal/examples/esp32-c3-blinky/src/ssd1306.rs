#![no_std]
#![no_main]

use esp_backtrace as _;
use hazard3_esp32_c3_hal as hal;
use hazard3_ssd1306::Ssd1306;
use hazard3_time::{Duration, Timer};

esp_bootloader_esp_idf::esp_app_desc!();

#[hazard3_executor::main(entry = "esp_riscv_rt::entry")]
async fn main(_spawner: hazard3_executor::Spawner) {
    let _peripherals = esp_hal::init(esp_hal::Config::default());
    hal::time_driver::init();

    let i2c = hal::i2c::I2c0::new(
        5,
        4,
        hal::i2c::Config { frequency: 100_000 },
    )
    .expect("I2C pin configuration is valid");

    let mut oled = Ssd1306::new(i2c, 0x3C);
    oled.init().await.expect("SSD1306 init");
    oled.clear();
    oled.draw_rect(0, 0, 128, 64, true);
    oled.draw_text(8, 1, "Hazard3");
    oled.draw_text(8, 3, "ESP32-C3");
    oled.draw_text(8, 5, "SSD1306");
    oled.flush().await.expect("SSD1306 flush");

    loop {
        Timer::after(Duration::from_secs(1)).await;
    }
}
