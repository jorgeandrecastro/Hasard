#![no_std]
#![no_main]

//! Blinky + UART banner on a GD32VW553 (compile-verified only, not yet
//! validated on hardware).
//!
//! LED on PB2 (as on common GD32VW553-IOT boards), UART1 TX on PB15
//! (alternate function 7). The baud divider assumes the reset IRC16M
//! clock prescaled to a 16 MHz USART input clock: adjust
//! `Config::input_clock_hz` to your clock tree.

use core::fmt::Write as _;
use core::panic::PanicInfo;

use embedded_hal::digital::OutputPin;
use hasard_gd32vw553_hal::gpio::{PORT_B, Pin};
use hasard_gd32vw553_hal::uart::{Config, Uart1};
use hasard_gd32vw553_hal::{entry, pac};

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}

#[entry]
fn main() -> ! {
    let per = unsafe { pac::Peripherals::steal() };

    // GPIOB + UART1 clocks (APB1). Pin conversion also enables GPIOB.
    per.rcu.apb1en().modify(|_r, w| w.uart1en().set_bit());

    let mut led = Pin::<PORT_B, 2>::new().into_output(false);
    // TX only example: route PB15 to UART1_TX (AF7). RX pin left alone.
    let _tx = Pin::<PORT_B, 15>::new().into_alternate_function(7);

    let mut uart = Uart1::new(per.uart1, Config::new(115_200, 16_000_000));

    let mut high = false;
    loop {
        if high {
            let _ = led.set_high();
        } else {
            let _ = led.set_low();
        }
        high = !high;
        let _ = uart.write_str("Hasard GD32VW553\r\n");
        for _ in 0..200_000 {
            core::hint::spin_loop();
        }
    }
}
