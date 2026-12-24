#![no_std]
#![no_main]

//! PWM LED fade, GD32VW553 (blocking): TIMER1_CH2 (PA2, AF1) drives an
//! external LED through a duty-cycle ramp. The onboard LED (PC13) has
//! no timer alternate function, hence the external LED.

use hasard_gd32vw553_hal::delay::Delay;
use hasard_gd32vw553_hal::gpio::{Pin, PORT_A};
use hasard_gd32vw553_hal::timer::Timer1Pwm;
use hasard_gd32vw553_hal::{entry, pac};
use panic_halt as _;

const INPUT_CLOCK_HZ: u32 = 16_000_000;

#[entry]
fn main() -> ! {
    let per = unsafe { pac::Peripherals::steal() };

    // TIMER1 clock (APB1).
    per.rcu.apb1en().modify(|_r, w| w.timer1en().set_bit());

    // External LED on PA2 = TIMER1_CH2/AF1 (see README wiring).
    let _pwm_pin = Pin::<PORT_A, 2>::new().into_alternate_function(1);

    let pwm = Timer1Pwm::<2>::new();
    pwm.init(INPUT_CLOCK_HZ, 1_000);

    let mut delay = Delay::<INPUT_CLOCK_HZ>::new();
    loop {
        for duty in (0..=100u8).chain((0..100u8).rev()) {
            pwm.set_duty_percent(duty);
            delay.delay_ms(10);
        }
    }
}
