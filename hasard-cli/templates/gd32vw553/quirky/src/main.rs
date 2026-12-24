#![no_std]
#![no_main]

//! Quirky on a 128x64 SSD1306 OLED over I2C0, GD32VW553 (blocking HAL).
//!
//! Cycles through three screens — Quirky, "Hello Hasard!!", inverted
//! Quirky — with a running counter refreshed every ~200 ms (busy-wait
//! delay, no timer driver yet). Async SSD1306 API driven by a trivial
//! noop-waker `block_on` (the HAL I2C futures are ready on first poll).

use core::future::Future;
use core::pin::pin;
use core::task::{Context, Poll, Waker};

use core::fmt::Write as _;

use embedded_hal::digital::OutputPin;
use embedded_sprites_macro::include_png_as_rgb565_sized;
use hasard_gd32vw553_hal::gpio::{Pin, PORT_A, PORT_B, PORT_C};
use hasard_gd32vw553_hal::i2c::{Config as I2cConfig, I2c0};
use hasard_gd32vw553_hal::uart::{Config as UartConfig, Usart0};
use hasard_gd32vw553_hal::{entry, pac};
use hasard_time_driver::{time_driver_impl, Driver};
use hasard_ssd1306::Ssd1306;
use hasard_ssd1306_sprites::{convert_rgb565, SpriteConfig, SpriteDrawExt};
use panic_halt as _;

static QUIRKY: (u32, u32, [u16; 4096]) = include_png_as_rgb565_sized!("assets/quirky.png");

const QUIRKY_BUF_LEN: usize = 64_usize.div_ceil(8) * 64;

/// Assumed USART/I2C input clock: the reset-default IRC16M. Adjust to your
/// clock tree if you reconfigure RCU (the HAL does not configure clocks).
const INPUT_CLOCK_HZ: u32 = 16_000_000;

/// Minimal Hasard time driver on the `mcycle` CSR (1 tick = 1 us at the
/// assumed 16 MHz input clock). `schedule_wake` is a no-op: the
/// `block_on` below spin-polls `now()`, which is all the SSD1306 init
/// delay needs. Replace with a timer/ECLIC driver when the HAL grows one.
struct McycleDriver;

impl Driver for McycleDriver {
    fn now(&self) -> u64 {
        let cycles = riscv::register::mcycle::read() as u64;
        cycles / u64::from((INPUT_CLOCK_HZ / 1_000_000).max(1))
    }

    fn schedule_wake(&self, _at: u64, _waker: &Waker) {}
}

time_driver_impl!(static TIME_DRIVER: McycleDriver = McycleDriver);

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

fn delay_approx_200ms() {
    // Rough busy-wait (~200 ms at 16 MHz); calibration pending hardware.
    for _ in 0..320_000 {
        core::hint::spin_loop();
    }
}

async fn run(mut oled: Ssd1306<I2c0>, mut uart: Usart0) {
    let _ = writeln!(uart, "Hasard GD32VW553 quirky (blocking)");
    // Onboard LED on PC13 (GD32VW553-IOT-V2 style boards; change the
    // pin if your board wires it elsewhere). Toggled once per frame below.
    let mut led = Pin::<PORT_C, 13>::new().into_output(false);
    let mut led_high = false;
    // Retry instead of hanging silently: a transient bus error (loose
    // SDA/SCL, a glitch) must not leave the screen dead forever.
    while oled.init().await.is_err() {
        delay_approx_200ms();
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
            // Recover and re-initialise, then retry the frame.
            while oled.init().await.is_err() {
                delay_approx_200ms();
            }
            continue;
        }
        let _ = writeln!(uart, "frame {}", counter);
        counter = counter.wrapping_add(1);
        delay_approx_200ms();
    }
}

#[entry]
fn main() -> ! {
    let per = unsafe { pac::Peripherals::steal() };

    // I2C0 clock (APB1). GPIOA clock is enabled by the pin conversions.
    per.rcu.apb1en().modify(|_r, w| w.i2c0en().set_bit());

    // I2C0: PA2 = SCL, PA3 = SDA, alternate function 4 (SPL example pins).
    let _scl = Pin::<PORT_A, 2>::new().into_alternate_function_open_drain(4);
    let _sda = Pin::<PORT_A, 3>::new().into_alternate_function_open_drain(4);

    let i2c = I2c0::new(per.i2c0, I2cConfig::new(INPUT_CLOCK_HZ));
    let oled = Ssd1306::new(i2c, 0x3C);

    // Serial logs over USART0 -> CH340 (PB15 = TXD/AF8, PA8 = RXD/AF2,
    // SPL USART Printf example routing), 115200 8N1.
    per.rcu.apb1en().modify(|_r, w| w.usart0en().set_bit());
    let _tx = Pin::<PORT_B, 15>::new().into_alternate_function(8);
    let _rx = Pin::<PORT_A, 8>::new().into_alternate_function(2);
    let uart = Usart0::new(per.usart0, UartConfig::new(115_200, INPUT_CLOCK_HZ));

    block_on(run(oled, uart));

    loop {
        core::hint::spin_loop();
    }
}
