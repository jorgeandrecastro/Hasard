#![no_std]
#![no_main]

use embedded_sprites_macro::include_png_as_rgb565_sized;
use hasard_bl61x_hal::i2c::{Config, I2c0};
use hasard_bl61x_hal::time::{khz, mhz};
use hasard_bl61x_hal::time_driver::Timer0Driver;
use hasard_bl61x_hal::pac;
use hasard_executor::Spawner;
use hasard_ssd1306::Ssd1306;
use hasard_ssd1306_sprites::{SpriteConfig, SpriteDrawExt, convert_rgb565};
use hasard_time::Timer;
use hasard_time_driver::time_driver_impl;
use panic_halt as _;

static QUIRKY: (u32, u32, [u16; 4096]) = include_png_as_rgb565_sized!("assets/quirky.png");

const QUIRKY_BUF_LEN: usize = 64_usize.div_ceil(8) * 64;

time_driver_impl!(static TIME_DRIVER: Timer0Driver = Timer0Driver::new());

#[hasard_executor::task]
async fn oled_task(mut oled: Ssd1306<I2c0>) {
    // Retry instead of hanging silently: a transient bus error (loose
    // SDA/SCL, a glitch) must not leave the screen dead forever. The
    // driver recovers the bus itself after errors, so re-init is enough.
    while oled.init().await.is_err() {
        Timer::after_millis(100).await;
    }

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

    let mut bits_inv = [0u8; QUIRKY_BUF_LEN];
    let mut mask_inv = [0u8; QUIRKY_BUF_LEN];
    let sprite_inv = convert_rgb565(
        pixels,
        *width as usize,
        *height as usize,
        &mut bits_inv,
        &mut mask_inv,
        SpriteConfig {
            threshold: 128,
            invert: true,
            chroma_key: None,
        },
    )
    .expect("Quirky sprite buffers are too small");

    // Cycle through three screens forever — Quirky, "Hello Hasard!!",
    // inverted Quirky — with a running counter on every screen. Each
    // 200 ms step is a full SSD1306 flush over I2C0; between flushes the
    // executor sleeps (E907 idle: `wfi` with interrupts enabled, and a
    // TIMER0 compare backup re-armed by the time driver on every wake).
    let mut counter: u32 = 0;
    loop {
        oled.clear();
        match counter % 3 {
            0 => oled.draw_sprite(&sprite, 32, 0),
            1 => {
                oled.draw_str(22, 3, b"Hello Hasard!!");
            }
            _ => oled.draw_sprite(&sprite_inv, 32, 0),
        }
        oled.draw_i16(0, 0, (counter % 32_767) as i16);
        if oled.flush().await.is_err() {
            // Recover and re-initialise, then retry the frame.
            while oled.init().await.is_err() {
                Timer::after_millis(100).await;
            }
            continue;
        }
        counter = counter.wrapping_add(1);
        Timer::after_millis(200).await;
    }
}

#[hasard_executor::main(entry = "hasard_bl61x_hal::entry")]
async fn main(spawner: Spawner) {
    let peripherals = pac::Peripherals::take().expect("peripherals already taken");
    TIME_DRIVER.init(&peripherals.glb);

    let i2c = I2c0::new(
        peripherals.i2c0,
        peripherals.glb,
        Config::new(mhz(40)).frequency(khz(100)),
    )
    .expect("I2C0 configuration is valid");
    let oled = Ssd1306::new(i2c, 0x3C);

    spawner.spawn(oled_task(oled).expect("failed to create OLED task"));
}
