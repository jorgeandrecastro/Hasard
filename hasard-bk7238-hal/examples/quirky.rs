#![no_std]
#![no_main]

//! Quirky on a 128x64 SSD1306 OLED over I2C2, BK7238 (polling HAL).
//!
//! BK7238 counterpart of the GD32VW553 quirky template: cycles three
//! screens (sprite, "Hello Hasard!!", inverted sprite) once per second,
//! with a running counter, and feeds the bootloader-enabled watchdog
//! on every frame. The SSD1306 async API is driven by a noop-waker
//! `block_on` (the HAL I2C futures are ready on first poll) and its
//! init delay by the HAL TIMER0 time driver (`schedule_wake` no-op,
//! spin-polled `now()`).
//!
//! Board wiring (NiceMCU XH-WB3S): OLED SCL -> P24, SDA -> P26
//! (3.3 V, external pull-ups or the pins' internal pull-ups), logs on
//! UART2 P0 TX / P1 RX at 115200 8N1, onboard LED on P6.
//!
//! Build (Tier-3 target, nightly + build-std):
//! `cargo +nightly build -Z build-std=core --target thumbv5te-none-eabi --features critical-section-impl,time-driver --example quirky --release`

use core::fmt::Write as _;
use core::future::Future;
use core::pin::pin;
use core::task::{Context, Poll, Waker};

use embedded_sprites_macro::include_png_as_rgb565_sized;
use hasard_bk7238_hal::gpio::Pin;
use hasard_bk7238_hal::i2c::{enable_clocks as i2c_clocks, I2c2};
use hasard_bk7238_hal::pac;
use hasard_bk7238_hal::time_driver::{init as timer_init, now_micros, TimerDriver};
use hasard_bk7238_hal::uart::{enable_clocks as uart_clocks, Uart2};
use hasard_bk7238_hal::wdt::feed as wdt_feed;
use hasard_ssd1306::Ssd1306;
use hasard_ssd1306_sprites::{convert_rgb565, SpriteConfig, SpriteDrawExt};
use hasard_time_driver::time_driver_impl;
use panic_halt as _;

static QUIRKY: (u32, u32, [u16; 4096]) = include_png_as_rgb565_sized!("examples/assets/quirky.png");

const QUIRKY_BUF_LEN: usize = 64_usize.div_ceil(8) * 64;

time_driver_impl!(static TIME_DRIVER: TimerDriver = TimerDriver);

fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let waker = Waker::noop();
    let mut context = Context::from_waker(waker);
    loop {
        if let Poll::Ready(output) = future.as_mut().poll(&mut context) {
            return output;
        }
        core::hint::spin_loop();
    }
}

fn delay_ms(ms: u64) {
    let start = now_micros();
    while now_micros().wrapping_sub(start) < ms * 1_000 {
        core::hint::spin_loop();
    }
}

const FRAME_DELAY_MS: u64 = 1_000;

fn boot_led_diagnostic() {
    let mut led = Pin::<6>::new().into_output(false);
    for i in 0..12 {
        if i % 2 == 0 {
            let _ = led.set_high();
        } else {
            let _ = led.set_low();
        }
        delay_ms(200);
    }
}

async fn run(mut oled: Ssd1306<I2c2>, mut uart: Uart2) {
    let _ = writeln!(uart, "Hasard BK7238 quirky (polling)");
    let mut led = Pin::<6>::new().into_output(false);
    let mut led_high = false;
    // Retry instead of hanging silently (loose SDA/SCL, glitch, ...).
    while oled.init().await.is_err() {
        delay_ms(200);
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

    let mut counter: u32 = 0;
    loop {
        if led_high {
            let _ = led.set_high();
        } else {
            let _ = led.set_low();
        }
        led_high = !led_high;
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
            while oled.init().await.is_err() {
                delay_ms(200);
            }
            continue;
        }
        let _ = writeln!(uart, "frame {}", counter);
        wdt_feed(&unsafe { pac::Wdt::steal() });
        counter = counter.wrapping_add(1);
        delay_ms(FRAME_DELAY_MS);
    }
}

#[no_mangle]
pub extern "C" fn main() -> ! {
    let per = unsafe { pac::Peripherals::steal() };

    // TIMER0 free-running tick for the SSD1306 init delay and WDT feed.
    timer_init(&per.icu, &per.timer);
    wdt_feed(&per.wdt);

    // Boot diagnostics: blink P6 and print before touching I2C.
    boot_led_diagnostic();
    let _tx = Pin::<0>::new().into_uart2_tx();
    let _rx = Pin::<1>::new().into_uart2_rx();
    uart_clocks(&per.icu);
    let mut uart = Uart2::new(per.uart2, 115_200);
    let _ = writeln!(uart, "Hasard BK7238 boot");

    // I2C2: P24 = SCL, P26 = SDA (second function, pull-ups on).
    let _scl = Pin::<24>::new().into_i2c2_scl();
    let _sda = Pin::<26>::new().into_i2c2_sda();
    i2c_clocks(&per.icu);
    let i2c = I2c2::new(per.i2c2, 400_000);
    let oled = Ssd1306::new(i2c, 0x3C);

    block_on(run(oled, uart));

    loop {
        core::hint::spin_loop();
    }
}
