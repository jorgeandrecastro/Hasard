#![no_std]
#![no_main]

use hasard_ch32::{gpio, input_capture, pwm, rcc};
use panic_halt as _;

fn delay_cycles(mut n: u32) { while n > 0 { core::hint::spin_loop(); n -= 1; } }
fn swj_free_pa15() {
    rcc::enable_afio();
    unsafe { let pcfr1 = 0x4001_0004u32 as *mut u32; let mut v = core::ptr::read_volatile(pcfr1); v &= !(0b111 << 24); v |= 0b010 << 24; core::ptr::write_volatile(pcfr1, v); }
}

fn wait_capture_timeout(cap: &input_capture::CaptureTim3, ch: input_capture::Channel) -> Option<u16> {
    let mut spins: u32 = 0;
    while !cap.is_captured(ch) {
        spins += 1;
        if spins > 2_000_000 { return None; }
        core::hint::spin_loop();
    }
    let v = cap.capture(ch);
    cap.clear_capture(ch);
    Some(v)
}

#[hasard_ch32::entry]
fn main() -> ! {
    rcc::enable_gpioa();
    swj_free_pa15();

    let mut led = gpio::Pin::<0, 15>::new();
    led.configure(gpio::Mode::Output(gpio::Speed::Mhz2));
    led.set_high();
    let mut pa8 = gpio::Pin::<0, 8>::new();
    pa8.configure(gpio::Mode::Output(gpio::Speed::Mhz2));
    pa8.set_low();

    // PWM source: TIM2_CH1 on PA0, 1 kHz, 50% (8 MHz HSI clock).
    let mut pa0 = gpio::Pin::<0, 0>::new();
    pwm::configure_pin(&mut pa0);
    let mut tim2 = pwm::PwmTim2::new(pwm::Config::new(8_000_000, 1_000));
    tim2.set_duty_percent(pwm::Channel::Ch1, 50);
    tim2.enable(pwm::Channel::Ch1);

    // Capture: TIM3_CH1 on PA6 (floating input). Jumper PA0 <-> PA6 required.
    let mut pa6 = gpio::Pin::<0, 6>::new();
    input_capture::configure_pin(&mut pa6);
    let cap = input_capture::CaptureTim3::new(input_capture::Channel::Ch1, input_capture::Edge::Rising, input_capture::Config::new(8_000_000, 1_000_000));

    // discard first edge
    cap.clear_capture(input_capture::Channel::Ch1);
    let _ = wait_capture_timeout(&cap, input_capture::Channel::Ch1);

    let mut ok_count: u32 = 0;
    for _ in 0..20 {
        let Some(a) = wait_capture_timeout(&cap, input_capture::Channel::Ch1) else { break; };
        let Some(b) = wait_capture_timeout(&cap, input_capture::Channel::Ch1) else { break; };
        let delta = b.wrapping_sub(a) as u32; // 1us ticks
        // 1 kHz => 1000 us period. Allow generous tolerance (800..1200 us).
        if delta >= 800 && delta <= 1200 { ok_count += 1; }
        delay_cycles(5_000);
    }

    let all_ok = ok_count == 20;
    loop {
        if all_ok {
            let on = unsafe { core::ptr::read_volatile(&all_ok) };
            let _ = on;
            led.set_low(); pa8.set_high(); delay_cycles(120_000);
            led.set_high(); pa8.set_low(); delay_cycles(120_000);
        } else {
            led.set_high();
            pa8.set_high(); delay_cycles(40_000); pa8.set_low(); delay_cycles(40_000);
            pa8.set_high(); delay_cycles(40_000); pa8.set_low(); delay_cycles(300_000);
        }
    }
}
