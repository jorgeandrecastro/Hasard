#![no_std]

use hasard_bl61x_hal::{
    i2c::{Config, I2c0},
    pac,
    time::{hz, khz},
};
use hasard_ssd1306::Ssd1306;

/// Call after board startup and a Hasard time driver have been initialized.
/// `xclk_hz` must match the board's actual XCLK frequency.
pub async fn show_oled(i2c: pac::I2c0, glb: pac::Glb, xclk_hz: u32) -> Result<(), hasard_bl61x_hal::i2c::Error> {
    let i2c = I2c0::new(i2c, glb, Config::new(hz(xclk_hz)).frequency(khz(100)))?;
    let mut oled = Ssd1306::new(i2c, 0x3c);
    oled.init().await?;
    oled.clear();
    oled.draw_rect(0, 0, 128, 64, true);
    oled.draw_text(8, 1, "Hasard");
    oled.draw_text(8, 3, "BL616");
    oled.draw_text(8, 5, "SSD1306");
    oled.flush().await
}
