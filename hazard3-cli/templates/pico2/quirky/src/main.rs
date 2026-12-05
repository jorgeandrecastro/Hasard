#![no_std]
#![no_main]

use core::sync::atomic::{AtomicU8, Ordering};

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

// 0 = démarrage (500 ms), 1 = aucun écran trouvé (très rapide),
// 2 = erreur init (rapide), 3 = erreur dessin (moyen), 4 = OK (lent, 1 s)
static STATUS: AtomicU8 = AtomicU8::new(0);

bind_interrupts!(struct Irqs {
    I2C0_IRQ => i2c::InterruptHandler<I2C0>;
});

#[hazard3_executor::task]
async fn blink_led(mut led: Output<'static>) {
    loop {
        let ms = match STATUS.load(Ordering::Relaxed) {
            0 => 500,
            1 => 50,
            2 => 120,
            3 => 250,
            _ => 1000,
        };
        led.set_high();
        Timer::after(Duration::from_millis(ms)).await;
        led.set_low();
        Timer::after(Duration::from_millis(ms)).await;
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
    config.frequency = Hertz(100_000); // lent d'abord, plus tolérant
    let mut i2c = i2c::I2c::new(p.I2C0, p.PIN_5, p.PIN_4, Irqs, config);

    // Détection de l'adresse : 0x3C ou 0x3D
    let addr = if i2c.write(0x3Cu8, &[0x00]).await.is_ok() {
        0x3C
    } else if i2c.write(0x3Du8, &[0x00]).await.is_ok() {
        0x3D
    } else {
        STATUS.store(1, Ordering::Relaxed);
        loop {
            Timer::after(Duration::from_secs(1)).await;
        }
    };

    let mut oled = Ssd1306::new(i2c, addr);

    if oled.init().await.is_err() {
        STATUS.store(2, Ordering::Relaxed);
    } else if draw_quirky(&mut oled).await.is_err() {
        STATUS.store(3, Ordering::Relaxed);
    } else {
        STATUS.store(4, Ordering::Relaxed);
    }

    loop {
        Timer::after(Duration::from_secs(1)).await;
    }
}