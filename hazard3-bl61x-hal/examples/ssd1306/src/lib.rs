#![no_std]

use hazard3_bl61x_hal::{i2c::I2c0, pac};
use hazard3_ssd1306::Ssd1306;

/// Call after board startup and a Hazard3 time driver have been initialized.
/// `xclk_hz` must match the board's actual XCLK frequency.
pub async fn show_oled(i2c: pac::I2c0, glb: pac::Glb, xclk_hz: u32) -> Result<(), hazard3_bl61x_hal::i2c::Error> {
    let i2c = I2c0::new(i2c, glb, xclk_hz, 100_000)?;
    let mut oled = Ssd1306::new(i2c, 0x3c);
    oled.init().await?;
    oled.clear();
    oled.draw_rect(0, 0, 128, 64, true);
    oled.draw_text(8, 1, "Hazard3");
    oled.draw_text(8, 3, "BL616");
    oled.draw_text(8, 5, "SSD1306");
    oled.flush().await
}
