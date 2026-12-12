#![no_std]
#![no_main]

use core::future::Future;
use core::pin::pin;
use core::task::{Context, Poll, Waker};

use embedded_hal::i2c::{ErrorType, Operation};
use embedded_hal_async::i2c::I2c as AsyncI2c;
use hasard_ch32::{
    entry,
    gpio::{PB6, PB7},
    i2c::{Config, Error, I2c, I2c1},
};
use hasard_ssd1306::Ssd1306;
use panic_halt as _;

type Bus = I2c<I2c1, PB6, PB7>;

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

#[entry]
fn main() -> ! {
    hasard_ch32::time_driver::init();
    let mut bus = Bus::new(PB6::new(), PB7::new(), Config::default().frequency(100_000))
        .expect("PB6/PB7 I2C1 pins");

    let result = block_on(async {
        let mut oled = Ssd1306::new(AsyncDisplayBus(&mut bus), 0x3c);
        if oled.init().await.is_err() {
            return false;
        }
        oled.clear();
        oled.draw_rect(0, 0, 127, 63, true);
        oled.draw_text(8, 1, "Async I2C");
        oled.draw_text(8, 3, "Polling mode");
        oled.draw_text(8, 5, "OLED: PASS");
        oled.flush().await.is_ok()
    });

    if !result {
        loop {
            core::hint::spin_loop();
        }
    }
    loop {
        core::hint::spin_loop();
    }
}
