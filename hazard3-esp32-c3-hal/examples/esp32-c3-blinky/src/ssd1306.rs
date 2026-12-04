#![no_std]
#![no_main]

use esp_backtrace as _;
use esp_println::println;
use hazard3_esp32_c3_hal as hal;
use hazard3_ssd1306::Ssd1306;
use hazard3_time::{Duration, Timer};

esp_bootloader_esp_idf::esp_app_desc!();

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

async fn render_scene(oled: &mut Ssd1306<hal::i2c::I2c0>) -> Result<(), &'static str> {
    oled.init().await.map_err(|_| "init failed (possible NACK)")?;
    oled.clear();
    oled.draw_rect(0, 0, 128, 64, true);
    oled.draw_text(8, 1, "Hazard3");
    oled.draw_text(8, 3, "ESP32-C3");
    oled.draw_text(8, 5, "SSD1306");
    oled.flush().await.map_err(|_| "flush failed (possible NACK)")?;
    Ok(())
}

#[hazard3_executor::main(entry = "esp_riscv_rt::entry")]
async fn main(spawner: hazard3_executor::Spawner) {
    let _peripherals = esp_hal::init(esp_hal::Config::default());
    hal::time_driver::init();

    spawner.spawn(blink_led().expect("spawn blink_led task"));

    let i2c = hal::i2c::I2c0::new(
        5,
        4,
        hal::i2c::Config::default().frequency(100_000)
    )
    .expect("I2C pin configuration is valid");

    let mut oled = Ssd1306::new(i2c, 0x3C);

    loop {
        match render_scene(&mut oled).await {
            Ok(()) => {
                println!("SSD1306 OK");
            }
            Err(err) => {
                println!("SSD1306 error: {}", err);
            }
        }
        Timer::after(Duration::from_secs(1)).await;
    }
}