#![no_std]
#![no_main]

//! EXTI button demo, GD32VW553: a 3-pin ON/OFF switch on PA2 toggles
//! the onboard LED (PC13) and logs `button!` over UART0 (CH340).
//! The wait parks on the ECLIC EXTI interrupt (SYSCFG-routed line);
//! without `gpio-irq` it polls the pin level cooperatively.

use embedded_hal::digital::OutputPin;
use hasard_gd32vw553_hal::gpio::{Input, Output, Pin, Pull, PORT_A, PORT_B, PORT_C};
use hasard_gd32vw553_hal::pac;
use hasard_gd32vw553_hal::uart::{Config as UartConfig, Usart0};
use hasard_executor::Spawner;
use panic_halt as _;

const INPUT_CLOCK_HZ: u32 = 16_000_000;

#[hasard_executor::task]
async fn button_task(
    mut button: Input<PORT_A, 2>,
    mut led: Output<PORT_C, 13>,
    mut uart: Usart0,
) {
    let _ = uart.write_async(b"Hasard GD32VW553 gpio-irq-button\r\n").await;
    let mut on = false;
    loop {
        button.wait_for_rising_edge().await;
        on = !on;
        if on {
            let _ = led.set_high();
        } else {
            let _ = led.set_low();
        }
        let _ = uart.write_async(b"button!\r\n").await;
    }
}

#[hasard_executor::main(entry = "hasard_gd32vw553_hal::entry")]
async fn main(spawner: Spawner) {
    let per = pac::Peripherals::take().expect("peripherals already taken");

    // Serial logs over USART0 -> CH340 (PB15 = TXD/AF8, PA8 = RXD/AF2).
    per.rcu.apb1en().modify(|_r, w| w.usart0en().set_bit());
    let _tx = Pin::<PORT_B, 15>::new().into_alternate_function(8);
    let _rx = Pin::<PORT_A, 8>::new().into_alternate_function(2);
    let uart = Usart0::new(per.usart0, UartConfig::new(115_200, INPUT_CLOCK_HZ));

    // 3-pin SPDT switch: common -> PA2, one side -> GND, other -> 3.3 V.
    // The switch drives the level, so no internal pull is needed.
    // For a push-button to GND use Pull::Up + wait_for_falling_edge().
    let button = Pin::<PORT_A, 2>::new().into_input(Pull::None);
    let led = Pin::<PORT_C, 13>::new().into_output(false);

    spawner.spawn(button_task(button, led, uart).expect("failed to create button task"));
}
