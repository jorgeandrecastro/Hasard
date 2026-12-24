#![no_std]
#![no_main]

//! Quirky on a 128x64 SSD1306 OLED over I2C0, GD32VW553 — the async
//! (executor + ECLIC) variant of the `quirky` template, mirroring the
//! BL616 one: the OLED runs as an executor task, I2C waits park on
//! EV/ER interrupts, and timeouts use the SysTimer time driver.
//!
//! Hardware-validated on a GD32VW553-IOT-V2 style board (ECLIC runtime,
//! SysTimer time driver and async I2C IRQ all confirmed working).

use embedded_hal::digital::OutputPin;
use embedded_sprites_macro::include_png_as_rgb565_sized;
use hasard_gd32vw553_hal::gpio::{Output, Pin, PORT_A, PORT_B, PORT_C};
use hasard_gd32vw553_hal::i2c::{Config as I2cConfig, I2c0};
use hasard_gd32vw553_hal::uart::{Config as UartConfig, Usart0};
use hasard_gd32vw553_hal::pac;
use hasard_gd32vw553_hal::time_driver::SysTimerDriver;
use hasard_executor::Spawner;
use hasard_ssd1306::Ssd1306;
use hasard_ssd1306_sprites::{convert_rgb565, SpriteConfig, SpriteDrawExt};
use hasard_time::Timer;
use hasard_time_driver::time_driver_impl;
use panic_halt as _;

static QUIRKY: (u32, u32, [u16; 4096]) = include_png_as_rgb565_sized!("assets/quirky.png");

const QUIRKY_BUF_LEN: usize = 64_usize.div_ceil(8) * 64;

/// Assumed I2C/SysTimer input clock: the reset-default IRC16M. Adjust to
/// your clock tree if you reconfigure RCU (the HAL does not configure
/// clocks beyond enabling peripherals).
const INPUT_CLOCK_HZ: u32 = 16_000_000;

time_driver_impl!(static TIME_DRIVER: SysTimerDriver = SysTimerDriver::new());

/// Serial console over USART0 (CH340): prints a banner, then echoes
/// every received byte back (type in the terminal to test the
/// interrupt-driven RX/TX paths).
#[hasard_executor::task]
async fn uart_task(mut uart: Usart0) {
    let _ = uart.write_async(b"Hasard GD32VW553 quirky-async\r\n").await;
    let mut buf = [0u8; 1];
    loop {
        match uart.read_async(&mut buf).await {
            Ok(n) if n > 0 => {
                let _ = uart.write_async(&buf[..n]).await;
            }
            Ok(_) => {}
            Err(_) => {
                let _ = uart.write_async(b"\r\n<overrun>\r\n").await;
            }
        }
    }
}

#[hasard_executor::task]
async fn oled_task(mut oled: Ssd1306<I2c0>) {
    // Retry instead of hanging silently: a transient bus error (loose
    // SDA/SCL, a glitch) must not leave the screen dead forever.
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
    // executor sleeps (N307 idle: `wfi` with interrupts enabled) and the
    // SysTimer time driver wakes it at the deadline.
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

/// Blinks the onboard LED (PC13 on GD32VW553-IOT-V2 style boards) at 1 Hz:
/// a heartbeat proving the executor + SysTimer time driver are driving
/// the loop even between OLED flushes.
#[hasard_executor::task]
async fn led_task(mut led: Output<PORT_C, 13>) {
    loop {
        let _ = led.set_high();
        Timer::after_millis(500).await;
        let _ = led.set_low();
        Timer::after_millis(500).await;
    }
}

#[hasard_executor::main(entry = "hasard_gd32vw553_hal::entry")]
async fn main(spawner: Spawner) {
    let per = pac::Peripherals::take().expect("peripherals already taken");
    TIME_DRIVER.init();

    // I2C0 clock (APB1). GPIOA clock is enabled by the pin conversions.
    per.rcu.apb1en().modify(|_r, w| w.i2c0en().set_bit());

    // I2C0: PA2 = SCL, PA3 = SDA, alternate function 4 (SPL example pins).
    let _scl = Pin::<PORT_A, 2>::new().into_alternate_function_open_drain(4);
    let _sda = Pin::<PORT_A, 3>::new().into_alternate_function_open_drain(4);

    let i2c = I2c0::new(per.i2c0, I2cConfig::new(INPUT_CLOCK_HZ));
    let oled = Ssd1306::new(i2c, 0x3C);

    // Serial logs over USART0 -> CH340 (PB15 = TXD/AF8, PA8 = RXD/AF2),
    // 115200 8N1.
    per.rcu.apb1en().modify(|_r, w| w.usart0en().set_bit());
    let _tx = Pin::<PORT_B, 15>::new().into_alternate_function(8);
    let _rx = Pin::<PORT_A, 8>::new().into_alternate_function(2);
    let uart = Usart0::new(per.usart0, UartConfig::new(115_200, INPUT_CLOCK_HZ));

    // Onboard LED on PC13 (change the pin if your board wires it elsewhere).
    let led = Pin::<PORT_C, 13>::new().into_output(false);
    spawner.spawn(led_task(led).expect("failed to create LED task"));

    spawner.spawn(uart_task(uart).expect("failed to create UART task"));
    spawner.spawn(oled_task(oled).expect("failed to create OLED task"));
}
