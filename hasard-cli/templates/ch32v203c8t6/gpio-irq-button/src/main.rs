#![no_std]
#![no_main]
#![feature(impl_trait_in_assoc_type)]

use core::fmt::Write;

use hasard_ch32::gpio::{self, Level, Mode, Pull, Speed};
use hasard_ch32::rcc::ClockConfig;
use hasard_ch32::time_driver::SystickDriver;
use hasard_ch32::{self as hal, exti, i2c, pac};
use hasard_executor::Spawner;
use hasard_ssd1306::{Ssd1306, prelude::*};
use heapless::String;
use {ch32_metapac as _, hasard_time_driver as _};

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    loop {
        core::hint::spin_loop();
    }
}

hasard_ch32::bind_interrupts! {}

hasard_time_driver::time_driver_impl!(static TIME_DRIVER: SystickDriver = SystickDriver::new());

static I2C1_RESOURCES: i2c::I2cResources<1, 2, 8, 1, 9> = i2c::I2cResources::new();

#[hasard_executor::main(entry = "hasard_ch32::entry")]
async fn main(_spawner: Spawner) {
    let p = pac::Peripherals::take().unwrap();
    let clocks = ClockConfig::default().freeze();
    TIME_DRIVER.init(clocks.hclk);

    // Onboard LED (PC13, active-low).
    let mut led = gpio::PC13::new();
    led.configure(Mode::Output(Speed::Mhz2));
    led.set_level(Level::High);

    // I2C1 on PB6/PB7 (remap=0) for SSD1306.
    let _pb6 = hal::gpio::PB6::new();
    let _pb7 = hal::gpio::PB7::new();
    let mut i2c1 = i2c::I2c::<pac::peripherals::I2C1, hal::gpio::PB6, hal::gpio::PB7>::new(
        p.I2C1,
        Default::default(),
        clocks.pclk1,
        0,
        &I2C1_RESOURCES,
    );
    let mut oled = Ssd1306::new(&mut i2c1, 0x3C);
    let _ = oled.init().await;
    oled.clear();
    oled.draw_text(0, 0, "BOOT IRQ (PA0)");
    oled.draw_text(0, 2, "Press BOOT/KEY");
    oled.draw_text(0, 4, "LED blinks PC13");
    oled.draw_text(0, 6, "IRQs: 0  n=0");
    let _ = oled.flush().await;

    // Onboard BOOT/KEY button on PA0 (active-low, internal pull-up) — no external button.
    // EXTI line 0, port A -> EXTI0 IRQ. Both edges (press+release).
    let mut boot = exti::ExtiInput::<0, 0>::new(gpio::PA0::new(), Pull::Up, exti::Edge::Both);

    let mut count: u32 = 0;
    loop {
        boot.wait_for_low().await; // press
        count = count.wrapping_add(1);
        led.set_level(Level::Low); // blink on

        let irqs = boot.irq_count();
        let mut line: String<21> = String::new();
        let _ = write!(&mut line, "IRQs:{:<5} n={:<4}", irqs, count % 10000);
        let mut pad = [b' '; 21];
        let bytes = line.as_bytes();
        pad[..bytes.len()].copy_from_slice(bytes);
        let text = core::str::from_utf8(&pad).unwrap_or("IRQs: ?          ");

        oled.fill_rect(0, 16, 127, 23, false);
        oled.draw_text(0, 2, "PRESSED        ");
        oled.fill_rect(0, 48, 127, 63, false);
        oled.draw_text(0, 6, text);
        let _ = oled.flush().await;

        boot.wait_for_high().await; // release
        led.set_level(Level::High); // off
        oled.fill_rect(0, 16, 127, 23, false);
        oled.draw_text(0, 2, "RELEASED       ");
        let _ = oled.flush().await;
    }
}
