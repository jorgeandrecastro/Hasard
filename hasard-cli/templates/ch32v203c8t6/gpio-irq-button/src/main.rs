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

// ---- board config (adjust for your PCB) ----
const OLED_ADDR: u8 = 0x3C;

// Onboard LED (set LED_ENABLED=false if your board has no confirmed LED).
const LED_ENABLED: bool = true;
const LED_PORT: u8 = 2; // 0=A,1=B,2=C
const LED_PIN: u8 = 13; // PC13
const LED_ACTIVE_LOW: bool = true;

// Button for IRQ test.
// Default: BOOT0 (PB8 on boards where BOOT0 is muxed with PB8), active-high, pull-down,
// like the BL616 BOOT button example. If BOOT0 is a dedicated strap-only pin on your
// board/package (not readable as GPIO at runtime), this will NOT trigger: set SCAN_PINS=true
// to find which GPIO actually changes, or wire a momentary button PA0->GND and use PA0.
const BTN_PORT: u8 = 1; // 0=A,1=B,2=C  (PB8)
const BTN_LINE: u8 = 8; // PB8 / BOOT0-mux
const BTN_PULL_UP: bool = false; // pull-down for active-high BOOT
const BTN_ACTIVE_LOW: bool = false;

// Set true to show live levels of candidate pins on OLED (to find the real button pin).
const SCAN_PINS: bool = false;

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

fn make_input<const P: u8, const N: u8>(mut p: gpio::Pin<P, N>, pull: Pull) -> gpio::Pin<P, N> {
    p.configure(Mode::Input(pull));
    p
}

fn led_set(on: bool) {
    if !LED_ENABLED {
        return;
    }
    let high = if LED_ACTIVE_LOW { !on } else { on };
    let mut led = gpio::Pin::<LED_PORT, LED_PIN>::new();
    led.configure(Mode::Output(Speed::Mhz2));
    led.set_level(if high { Level::High } else { Level::Low });
}

async fn scan_mode(oled: &mut Ssd1306<AsyncDisplayBus<'_>>) -> ! {
    // candidate button pins: adjust as needed for your board
    let mut pa0 = make_input(gpio::PA0::new(), Pull::Up);
    let mut pa8 = make_input(gpio::Pin::<0, 8>::new(), Pull::Up);
    let mut pb2 = make_input(gpio::Pin::<1, 2>::new(), Pull::Down); // BOOT1 strap
    let mut pb8 = make_input(gpio::PB8::new(), Pull::Down); // often BOOT0-muxed: may NOT be readable
    let mut pc13 = make_input(gpio::PC13::new(), Pull::Up);
    loop {
        let a0 = pa0.is_high() as u8;
        let a8 = pa8.is_high() as u8;
        let b2 = pb2.is_high() as u8;
        let b8 = pb8.is_high() as u8;
        let c13 = pc13.is_high() as u8;
        let mut l1 = heapless::String::<24>::new();
        let mut l2 = heapless::String::<24>::new();
        let mut l3 = heapless::String::<24>::new();
        let _ = write!(&mut l1, "PA0={} PA8={} C13={}", a0, a8, c13);
        let _ = write!(&mut l2, "PB8={} PB2/BT1={}", b8, b2);
        let _ = write!(&mut l3, "chg=pressed btn");
        oled.clear();
        oled.draw_rect(0, 0, 127, 63, true);
        oled.draw_text(0, 0, "PIN SCAN (levels)");
        oled.draw_text(0, 2, l1.as_str());
        oled.draw_text(0, 3, l2.as_str());
        oled.draw_text(0, 5, l3.as_str());
        oled.draw_text(0, 6, "set BTN_PORT/LINE");
        let _ = oled.flush().await;
        // crude delay
        for _ in 0..200_000 {
            core::hint::spin_loop();
        }
    }
}

async fn run() -> ! {
    led_set(false);

    let mut bus = Bus::new(
        hal::gpio::PB6::new(),
        hal::gpio::PB7::new(),
        Config::default().frequency(100_000),
    )
    .expect("PB6/PB7 I2C1 pins");
    let mut oled = Ssd1306::new(AsyncDisplayBus(&mut bus), OLED_ADDR);
    let _ = oled.init().await;
    oled.clear();
    oled.draw_rect(0, 0, 127, 63, true);
    oled.draw_text(8, 1, "CH32 IRQ TEST");
    oled.draw_text(8, 3, "boot/key test");
    let _ = oled.flush().await;

    if SCAN_PINS {
        scan_mode(&mut oled).await;
    }

    let pull = if BTN_PULL_UP { Pull::Up } else { Pull::Down };
    let btn_pin = gpio::Pin::<BTN_PORT, BTN_LINE>::new();
    let mut boot = exti::ExtiInput::<BTN_PORT, BTN_LINE>::new(btn_pin, pull, exti::Edge::Both);

    let mut count: u32 = 0;
    loop {
        // wait for press
        if BTN_ACTIVE_LOW {
            boot.wait_for_low().await;
        } else {
            boot.wait_for_high().await;
        }
        count = count.wrapping_add(1);
        led_set(true);

        let irqs = boot.irq_count();
        let mut line2 = heapless::String::<24>::new();
        let _ = write!(&mut line2, "IRQs:{:<6} n={}", irqs, count % 10000);
        oled.clear();
        oled.draw_rect(0, 0, 127, 63, true);
        oled.draw_text(8, 1, "CH32 IRQ TEST");
        oled.draw_text(8, 2, "BTN IRQ EXTI");
        oled.draw_text(8, 3, line2.as_str());
        oled.draw_text(8, 5, "PRESSED  LED ON");
        let _ = oled.flush().await;

        // wait for release
        if BTN_ACTIVE_LOW {
            boot.wait_for_high().await;
        } else {
            boot.wait_for_low().await;
        }
        led_set(false);

        let irqs = boot.irq_count();
        let mut line2 = heapless::String::<24>::new();
        let _ = write!(&mut line2, "IRQs:{:<6} n={}", irqs, count % 10000);
        oled.clear();
        oled.draw_rect(0, 0, 127, 63, true);
        oled.draw_text(8, 1, "CH32 IRQ TEST");
        oled.draw_text(8, 2, "BTN IRQ EXTI");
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
