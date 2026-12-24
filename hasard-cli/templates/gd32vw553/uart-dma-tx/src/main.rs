#![no_std]
#![no_main]

//! UART DMA TX demo: sends a line over USART0 (CH340) using DMA
//! channel 7 / SUBPERI4 (GD32VW55x mapping), then toggles LED PC13.

use embedded_hal::digital::OutputPin;
use hasard_gd32vw553_hal::gpio::{Pin, PORT_A, PORT_B, PORT_C};
use hasard_gd32vw553_hal::pac;
use hasard_gd32vw553_hal::uart::{Config as UartConfig, Usart0};
use hasard_gd32vw553_hal::{delay, entry};
use panic_halt as _;

const INPUT_CLOCK_HZ: u32 = 16_000_000;

#[entry]
fn main() -> ! {
    let per = pac::Peripherals::take().expect("peripherals already taken");
    per.rcu.apb1en().modify(|_r, w| w.usart0en().set_bit());
    let _tx = Pin::<PORT_B, 15>::new().into_alternate_function(8);
    let _rx = Pin::<PORT_A, 8>::new().into_alternate_function(2);
    let mut uart = Usart0::new(per.usart0, UartConfig::new(115_200, INPUT_CLOCK_HZ));
    let mut led = Pin::<PORT_C, 13>::new().into_output(false);
    let mut delay: delay::Delay<INPUT_CLOCK_HZ> = delay::Delay::new();
    let mut on = false;

    uart.write_all(b"Hasard GD32VW553 uart-dma-tx\r\n");
    let msg: [u8; 10] = *b"dma tick\r\n";
    loop {
        match uart.write_all_dma_blocking(7, 4, &msg) {
            Ok(()) => {}
            Err(_) => uart.write_all(b"dma err\r\n"),
        }
        on = !on;
        if on { let _ = led.set_high(); } else { let _ = led.set_low(); }
        delay.delay_ms(500);
    }
}
