#![no_std]
#![no_main]

use hasard_ch32::{gpio, pwm, rcc};
use panic_halt as _;

fn delay_cycles(mut n: u32) {
    while n > 0 {
        core::hint::spin_loop();
        n -= 1;
    }
}

fn swj_free_pa15() {
    rcc::enable_afio();
    // SWJ_CFG = 0b010 (JTAG-DP disabled, SW-DP enabled) frees PA15/PB3/PB4.
    unsafe {
        let pcfr1 = 0x4001_0004u32 as *mut u32;
        let mut v = core::ptr::read_volatile(pcfr1);
        v &= !(0b111 << 24);
        v |= 0b010 << 24;
        core::ptr::write_volatile(pcfr1, v);
    }
}

#[hasard_ch32::entry]
fn main() -> ! {
    // HSI 8MHz default.

    rcc::enable_gpioa();
    swj_free_pa15();

    // PA15 = onboard LED (active-low on this board), GPIO push-pull.
    let mut led = gpio::Pin::<0, 15>::new();
    led.configure(gpio::Mode::Output(gpio::Speed::Mhz50));
    let mut led_on = true;
    led.set_low(); // active-low: ON initially

    // PA8 = TIM1_CH1 (default remap), AF push-pull 50MHz.
    let mut pa8 = gpio::Pin::<0, 8>::new();
    pwm::configure_pin(&mut pa8);

    // TIM1 is an advanced timer (BDTR.MOE set by driver). 1 kHz fade on PA8.
    let mut tim1 = pwm::PwmTim1::new(pwm::Config::new(8_000_000, 1_000));
    tim1.enable(pwm::Channel::Ch1);

    let mut duty: i16 = 0;
    let mut dir: i16 = 2;
    let mut tick: u16 = 0;
    loop {
        // Hardware PWM fades PA8 independently.
        tim1.set_duty_percent(pwm::Channel::Ch1, duty as u8);
        duty += dir;
        if duty >= 100 {
            duty = 100;
            dir = -2;
        }
        if duty <= 0 {
            duty = 0;
            dir = 2;
        }

        // Blink PA15 in the CPU loop to prove PWM runs in hardware.
        tick = tick.wrapping_add(1);
        if tick % 20 == 0 {
            led_on = !led_on;
            if led_on {
                led.set_low(); // active-low
            } else {
                led.set_high();
            }
        }

        delay_cycles(20_000);
    }
}
