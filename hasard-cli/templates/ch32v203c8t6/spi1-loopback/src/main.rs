#![no_std]
#![no_main]

use core::fmt::Write;
use core::future::Future;
use core::pin::pin;
use core::task::{Context, Poll, Waker};

use embedded_hal_async::i2c::{ErrorType, I2c as AsyncI2c, Operation};
use embedded_hal_async::spi::SpiBus;
use hasard_ch32::i2c::{Config, Error, I2c, I2c1};
use hasard_ch32::spi::{Config as SpiConfig, Spi};
use hasard_ch32::{self as hal, time_driver};
use hasard_ssd1306::Ssd1306;
use panic_halt as _;

const OLED_ADDR: u8 = 0x3C;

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
    oled.draw_text(8,1,"CH32 SPI1 IRQ");
    oled.draw_text(8,3,"loopback PA7-PA6");
    let _ = oled.flush().await;

    // SPI1: PA5=SCK, PA6=MISO, PA7=MOSI. Jumper MOSI<->MISO (PA7<->PA6).
    let mut spi = Spi::new_spi1(hal::gpio::PA5::new(), hal::gpio::PA6::new(), hal::gpio::PA7::new(), SpiConfig::default());
    let mut n: u32 = 0;
    let mut ok: u32 = 0;
    let mut bad: u32 = 0;
    loop {
        let tx = (n as u8).wrapping_mul(7).wrapping_add(0x3A);
        let mut buf = [tx];
        let res = spi.transfer_in_place(&mut buf).await;
        let rxv = buf[0];
        match res {
            Ok(()) => { n = n.wrapping_add(1); if rxv == tx { ok = ok.wrapping_add(1); } else { bad = bad.wrapping_add(1); } }
            Err(_) => { bad = bad.wrapping_add(1); }
        }
        let irqs = spi.irq_count();
        let mut l2 = heapless::String::<32>::new();
        let mut l3 = heapless::String::<32>::new();
        let mut l4 = heapless::String::<32>::new();
        let _ = write!(&mut l2, "tx={:02X} rx={:02X}", tx, rxv);
        let _ = write!(&mut l3, "ok={} bad={}", ok % 10000, bad % 10000);
        let _ = write!(&mut l4, "irqs={}", irqs);
        oled.clear();
        oled.draw_rect(0,0,127,63,true);
        oled.draw_text(4,0,"CH32 SPI1 IRQ");
        oled.draw_text(4,2,l2.as_str());
        oled.draw_text(4,4,l3.as_str());
        oled.draw_text(4,6,l4.as_str());
        let _ = oled.flush().await;
        for _ in 0..200_000u32 { core::hint::spin_loop(); }
    }
}

#[hal::entry]
fn main() -> ! {
    time_driver::init();
    block_on(run())
}
