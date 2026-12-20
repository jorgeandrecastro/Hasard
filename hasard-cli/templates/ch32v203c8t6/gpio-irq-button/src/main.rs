#![no_std]
#![no_main]

use core::fmt::Write;
use core::future::Future;
use core::pin::pin;
use core::task::{Context, Poll, Waker};

use embedded_hal_async::i2c::{ErrorType, I2c as AsyncI2c, Operation};
use hasard_ch32::gpio::{self, Level, Mode, Pull, Speed};
use hasard_ch32::i2c::{Config, Error, I2c, I2c1};
use hasard_ch32::{self as hal, exti, time_driver};
use hasard_ssd1306::Ssd1306;
use panic_halt as _;

type Bus = I2c<I2c1, hal::gpio::PB6, hal::gpio::PB7>;

struct AsyncDisplayBus<'a>(&'a mut Bus);

impl ErrorType for AsyncDisplayBus<'_> {
    type Error = Error;
}

impl AsyncI2c for AsyncDisplayBus<'_> {
    async fn transaction(
        &mut self,
        address: u8,
        operations: &mut [Operation<'_>],
    ) -> Result<(), Self::Error> {
        AsyncI2c::transaction(self.0, address, operations).await
    }
}

fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(output) = future.as_mut().poll(&mut context) {
            return output;
        }
        core::hint::spin_loop();
    }
}

async fn run() -> ! {
    // Onboard LED (PC13, active-low).
    let mut led = gpio::PC13::new();
    led.configure(Mode::Output(Speed::Mhz2));
    led.set_level(Level::High);

    // I2C1 on PB6/PB7 (remap=0) for SSD1306.
    let mut bus = Bus::new(
        hal::gpio::PB6::new(),
        hal::gpio::PB7::new(),
        Config::default().frequency(100_000),
    )
    .expect("PB6/PB7 I2C1 pins");
    let mut oled = Ssd1306::new(AsyncDisplayBus(&mut bus), 0x3C);
    let _ = oled.init().await;
    oled.clear();
    oled.draw_rect(0, 0, 127, 63, true);
    oled.draw_text(8, 1, "CH32 IRQ TEST");
    oled.draw_text(8, 2, "BOOT/KEY PA0");
    oled.draw_text(8, 3, "press button");
    oled.draw_text(8, 5, "IRQs:0  n=0");
    let _ = oled.flush().await;

    // Onboard BOOT/KEY button on PA0 (active-low, pull-up) — no external button.
    // EXTI line 0, port A -> EXTI0 IRQ.
    let mut boot = exti::ExtiInput::<0, 0>::new(gpio::PA0::new(), Pull::Up, exti::Edge::Both);

    let mut count: u32 = 0;
    loop {
        boot.wait_for_low().await; // press
        count = count.wrapping_add(1);
        led.set_level(Level::Low); // LED on

        let irqs = boot.irq_count();
        let mut line2 = heapless::String::<21>::new();
        let mut line3 = heapless::String::<21>::new();
        let _ = write!(&mut line2, "IRQs:{:<6} n={}", irqs, count % 10000);
        let _ = write!(&mut line3, "PRESSED  LED ON");

        oled.clear();
        oled.draw_rect(0, 0, 127, 63, true);
        oled.draw_text(8, 1, "CH32 IRQ TEST");
        oled.draw_text(8, 2, "BOOT/KEY PA0");
        oled.draw_text(8, 3, line2.as_str());
        oled.draw_text(8, 5, line3.as_str());
        let _ = oled.flush().await;

        boot.wait_for_high().await; // release
        led.set_level(Level::High); // LED off

        let irqs = boot.irq_count();
        let mut line2 = heapless::String::<21>::new();
        let _ = write!(&mut line2, "IRQs:{:<6} n={}", irqs, count % 10000);
        oled.clear();
        oled.draw_rect(0, 0, 127, 63, true);
        oled.draw_text(8, 1, "CH32 IRQ TEST");
        oled.draw_text(8, 2, "BOOT/KEY PA0");
        oled.draw_text(8, 3, line2.as_str());
        oled.draw_text(8, 5, "RELEASED LED OFF");
        let _ = oled.flush().await;
    }
}

#[hal::entry]
fn main() -> ! {
    time_driver::init();
    block_on(run())
}
