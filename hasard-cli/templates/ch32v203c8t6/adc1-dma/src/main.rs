#![no_std]
#![no_main]

use hasard_ch32::{adc, gpio, rcc};
use panic_halt as _;

fn delay_cycles(mut n: u32) { while n > 0 { core::hint::spin_loop(); n -= 1; } }

fn swj_free_pa15() {
    rcc::enable_afio();
    unsafe { let pcfr1 = 0x4001_0004u32 as *mut u32; let mut v = core::ptr::read_volatile(pcfr1); v &= !(0b111 << 24); v |= 0b010 << 24; core::ptr::write_volatile(pcfr1, v); }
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

    // PA1 analog input (ADC1 CH1). Pot wiper -> PA1, ends -> GND/3.3V.
    let mut pa1 = gpio::Pin::<0, 1>::new();
    pa1.configure(gpio::Mode::Analog);

    let mut adc = adc::Adc1::new(adc::Config::default());
    let ch = adc::Channel::Ch1; // PA1

    let mut buf = [0u16; 16];
    let mut ok = true;
    for _ in 0..20 {
        for v in buf.iter_mut() { *v = 0xFFFF; }
        match adc.read_raw_dma(ch, &mut buf) {
            Ok(()) => { for &v in buf.iter() { if v > 4095 { ok = false; break; } } }
            Err(_) => { ok = false; }
        }
        if !ok { break; }
        delay_cycles(10_000);
    }

    let mut sum: u32 = 0;
    for &v in buf.iter() { sum += v as u32; }
    let avg = (sum / (buf.len() as u32)) as u16; // 0..4095

    let mut t: u32 = 0;
    loop {
        if ok {
            let on = t % 2 == 0;
            if on { led.set_low(); pa8.set_high(); } else { led.set_high(); pa8.set_low(); }
            let d = 30_000u32 + (4095u32 - (avg as u32)) * 60;
            delay_cycles(d);
            t = t.wrapping_add(1);
        } else {
            led.set_high();
            pa8.set_high(); delay_cycles(40_000); pa8.set_low(); delay_cycles(40_000);
            pa8.set_high(); delay_cycles(40_000); pa8.set_low(); delay_cycles(300_000);
        }
    }
}
