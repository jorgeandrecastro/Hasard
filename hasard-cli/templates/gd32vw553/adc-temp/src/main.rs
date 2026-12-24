#![no_std]
#![no_main]

//! ADC internal temperature + Vrefint demo, GD32VW553 (blocking):
//! prints the die temperature (SPL example formula) and the Vrefint
//! voltage over UART0 (CH340) every 500 ms. No external hardware
//! needed — both channels are internal.

use core::fmt::Write as _;

use embedded_hal::digital::OutputPin;
use hasard_gd32vw553_hal::adc::{Adc, Channel, Config as AdcConfig};
use hasard_gd32vw553_hal::delay::Delay;
use hasard_gd32vw553_hal::gpio::{Pin, PORT_A, PORT_B, PORT_C};
use hasard_gd32vw553_hal::uart::{Config as UartConfig, Usart0};
use hasard_gd32vw553_hal::{entry, pac};
use panic_halt as _;

const INPUT_CLOCK_HZ: u32 = 16_000_000;

#[entry]
fn main() -> ! {
    let per = unsafe { pac::Peripherals::steal() };

    // Serial logs over USART0 -> CH340 (PB15 = TXD/AF8, PA8 = RXD/AF2).
    per.rcu.apb1en().modify(|_r, w| w.usart0en().set_bit());
    let _tx = Pin::<PORT_B, 15>::new().into_alternate_function(8);
    let _rx = Pin::<PORT_A, 8>::new().into_alternate_function(2);
    let mut uart = Usart0::new(per.usart0, UartConfig::new(115_200, INPUT_CLOCK_HZ));
    let _ = writeln!(uart, "Hasard GD32VW553 adc-temp");

    let mut adc = Adc::new(per.adc, AdcConfig::default());
    let mut led = Pin::<PORT_C, 13>::new().into_output(false);
    let mut delay = Delay::<INPUT_CLOCK_HZ>::new();

    let mut high = false;
    loop {
        if high {
            let _ = led.set_high();
        } else {
            let _ = led.set_low();
        }
        high = !high;

        let raw_temp = adc.read(Channel::Temperature);
        let raw_vref = adc.read(Channel::Vref);

        // SPL temperature example formula, in integer millivolts:
        //   T = (1.43 - raw * 3.3 / 4096) * 1000 / 4.3 + 25  [degC]
        let temp_mv = u32::from(raw_temp) * 3300 / 4096;
        let temp_c10 = ((1430i32 - temp_mv as i32) * 1000 / 43) / 10 + 250;
        let vref_mv = u32::from(raw_vref) * 3300 / 4096;
        let _ = writeln!(
            uart,
            "temp_raw={} ({}.{} C) vref_raw={} ({} mV)",
            raw_temp,
            temp_c10 / 10,
            (temp_c10 % 10).abs(),
            raw_vref,
            vref_mv
        );

        delay.delay_ms(500);
    }
}
