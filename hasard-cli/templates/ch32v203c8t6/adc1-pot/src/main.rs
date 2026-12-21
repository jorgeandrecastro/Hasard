#![no_std]
#![no_main]

use core::fmt::Write;
use core::future::Future;
use core::pin::pin;
use core::task::{Context, Poll, Waker};

use embedded_hal_async::i2c::{ErrorType, I2c as AsyncI2c, Operation};
use hasard_ch32::adc::{Adc1, Channel, Config as AdcConfig};
use hasard_ch32::gpio::{self, Mode};
use hasard_ch32::i2c::{Config, Error, I2c, I2c1};
use hasard_ch32::{self as hal, time_driver};
use hasard_ssd1306::Ssd1306;
use panic_halt as _;

const OLED_ADDR: u8 = 0x3C;
// Potentiometer middle -> PA1, sides -> GND / 3.3V. (or tie PA1 to GND/3.3V to test)
const ADC_PORT: u8 = 0;
const ADC_PIN: u8 = 1;

type Bus = I2c<I2c1, hal::gpio::PB6, hal::gpio::PB7>;
struct AsyncDisplayBus<'a>(&'a mut Bus);
impl ErrorType for AsyncDisplayBus<'_> { type Error = Error; }
impl AsyncI2c for AsyncDisplayBus<'_> {
    async fn transaction(&mut self, address: u8, operations: &mut [Operation<'_>]) -> Result<(), Self::Error> {
        AsyncI2c::transaction(self.0, address, operations).await
    }
}
fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    loop { if let Poll::Ready(output) = future.as_mut().poll(&mut context) { return output; } core::hint::spin_loop(); }
}

async fn run() -> ! {
    let mut bus = Bus::new(hal::gpio::PB6::new(), hal::gpio::PB7::new(), Config::default().frequency(100_000)).expect("PB6/PB7 I2C1 pins");
    let mut oled = Ssd1306::new(AsyncDisplayBus(&mut bus), OLED_ADDR);
    let _ = oled.init().await;
    oled.clear();
    oled.draw_rect(0,0,127,63,true);
    oled.draw_text(8,1,"CH32 ADC1 IRQ");
    oled.draw_text(8,3,"PA1 reading...");
    let _ = oled.flush().await;

    let mut pin = gpio::Pin::<ADC_PORT, ADC_PIN>::new();
    pin.configure(Mode::Analog);
    let ch = Channel::from_gpio(ADC_PORT, ADC_PIN).expect("adc channel");
    let mut adc = Adc1::new(AdcConfig::default());

    loop {
        let raw = match adc.read_raw_async(ch).await {
            Ok(r) => r,
            Err(_) => {
                oled.clear();
                oled.draw_rect(0,0,127,63,true);
                oled.draw_text(8,1,"CH32 ADC1 IRQ");
                oled.draw_text(8,3,"read timeout");
                let _ = oled.flush().await;
                continue;
            }
        };
        let mv = (raw as u32 * 3300) / 4095;
        let irqs = adc.irq_count();
        let mut l2 = heapless::String::<24>::new();
        let mut l3 = heapless::String::<24>::new();
        let _ = write!(&mut l2, "raw={} mv={}", raw, mv);
        let _ = write!(&mut l3, "irqs={}", irqs);
        oled.clear();
        oled.draw_rect(0,0,127,63,true);
        oled.draw_text(4,1,"CH32 ADC1 IRQ");
        oled.draw_text(4,3,l2.as_str());
        oled.draw_text(4,5,l3.as_str());
        let _ = oled.flush().await;
        for _ in 0..200_000u32 { core::hint::spin_loop(); }
    }
}

#[hal::entry]
fn main() -> ! {
    time_driver::init();
    block_on(run())
}
