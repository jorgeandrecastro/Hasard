#![no_std]
#![no_main]

//! Free-watchdog demo, GD32VW553 (blocking): boots, prints the reset
//! cause flags over UART0 (CH340), feeds the FWDGT while the onboard
//! LED (PC13) blinks, then deliberately stops feeding — the watchdog
//! resets the chip after ~8 s and the next boot banner shows
//! `fwdgt=1`. The cycle repeats forever.

use core::fmt::Write as _;

use embedded_hal::digital::OutputPin;
use hasard_gd32vw553_hal::delay::Delay;
use hasard_gd32vw553_hal::gpio::{Pin, PORT_A, PORT_B, PORT_C};
use hasard_gd32vw553_hal::uart::{Config as UartConfig, Usart0};
use hasard_gd32vw553_hal::wdg::{Config as WdgConfig, Fwdgt, Prescaler};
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

    let _ = writeln!(uart, "Hasard GD32VW553 iwdg-reset");
    let flags = per.rcu.rstsck().read();
    let _ = writeln!(
        uart,
        "reset flags: por={} sw={} fwdgt={} wwdgt={} lp={}",
        flags.porrstf().bit() as u8,
        flags.swrstf().bit() as u8,
        flags.fwdgtrstf().bit() as u8,
        flags.wwdgtrstf().bit() as u8,
        flags.lprstf().bit() as u8,
    );
    // Clear the latched flags so the next boot reports only its own cause.
    per.rcu.rstsck().modify(|_r, w| w.rstfc().set_bit());

    let mut led = Pin::<PORT_C, 13>::new().into_output(false);
    let mut delay = Delay::<INPUT_CLOCK_HZ>::new();

    let mut wdg = Fwdgt::new(
        per.fwdgt,
        WdgConfig {
            prescaler: Prescaler::Div64,
            reload: 0xFFF,
        },
    );
    let _ = writeln!(uart, "watchdog armed (~8s): feeding for 5s...");

    let mut tick: u32 = 0;
    loop {
        if tick % 2 == 0 {
            let _ = led.set_high();
        } else {
            let _ = led.set_low();
        }
        if tick < 10 {
            wdg.feed();
            let _ = writeln!(uart, "tick {} (fed)", tick);
        } else if tick == 10 {
            let _ = writeln!(uart, "stopping feed: watchdog reset expected");
        }
        tick = tick.wrapping_add(1);
        delay.delay_ms(500);
    }
}
