#![no_std]
#![no_main]

use core::future::Future;
use core::pin::pin;
use core::task::{Context, Poll, Waker};

use embedded_hal_async::i2c::{ErrorType, I2c as AsyncI2c, Operation};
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

fn show(oled: &mut Ssd1306<AsyncDisplayBus<'_>>, line1: &str, line2: &str, line3: &str) {
    oled.clear();
    oled.draw_rect(0, 0, 127, 63, true);
    oled.draw_text(8, 1, "CH32 IRQ TEST");
    oled.draw_text(8, 2, line1);
    oled.draw_text(8, 3, line2);
    oled.draw_text(8, 5, line3);
    let _ = block_on(oled.flush());
}

#[entry]
fn main() -> ! {
    hasard_ch32::time_driver::init();
    let mut bus = Bus::new(PB6::new(), PB7::new(), Config::default().frequency(100_000))
        .expect("PB6/PB7 I2C1 pins");

    let before = bus.irq_count();
    let mut ok = true;
    {
        let mut oled = Ssd1306::new(AsyncDisplayBus(&mut bus), 0x3c);
        if block_on(oled.init()).is_err() {
            ok = false;
        } else {
            for _ in 0..2 {
                oled.clear();
                oled.draw_rect(0, 0, 127, 63, true);
                oled.draw_text(8, 1, "CH32 IRQ TEST");
                oled.draw_text(8, 3, "running...");
                if block_on(oled.flush()).is_err() {
                    ok = false;
                    break;
                }
            }
        }
    }
    let after = bus.irq_count();
    let delta = after.wrapping_sub(before);

    let mut bus2 = bus;
    let mut oled = Ssd1306::new(AsyncDisplayBus(&mut bus2), 0x3c);
    let _ = block_on(oled.init());

    let mut nbuf = [b' '; 16];
    let mut n = delta;
    let mut i = nbuf.len();
    if n == 0 {
        i -= 1;
        nbuf[i] = b'0';
    } else {
        while n > 0 && i > 0 {
            i -= 1;
            nbuf[i] = b'0' + (n % 10) as u8;
            n /= 10;
        }
    }
    let nstr = core::str::from_utf8(&nbuf[i..]).unwrap_or("?");

    let mut line2 = *b"IRQs:           ";
    let bytes = nstr.as_bytes();
    let start = 6usize;
    let end = (start + bytes.len()).min(line2.len());
    line2[start..end].copy_from_slice(&bytes[..(end - start)]);
    let line2s = core::str::from_utf8(&line2[..end]).unwrap_or("IRQs: ?");

    let line1 = if !ok { "I2C: ERR" } else { "I2C: OK" };
    let line3 = if delta > 0 { "IRQ: PASS >0" } else { "IRQ: FAIL =0" };

    show(&mut oled, line1, line2s, line3);

    loop {
        core::hint::spin_loop();
    }
}
