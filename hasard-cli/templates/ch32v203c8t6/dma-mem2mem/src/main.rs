#![no_std]
#![no_main]

use hasard_ch32::{dma, gpio, rcc};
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

fn run_dma_tests() -> bool {
    let mut src = [0u8; 64];
    for (i, b) in src.iter_mut().enumerate() {
        *b = (i as u8).wrapping_mul(7).wrapping_add(3);
    }
    let mut dst = [0u8; 64];
    let ok8 = dma::mem2mem_copy_u8(dma::Dma1Channel::Ch1, &src, &mut dst).is_ok() && dst == src;

    let mut src16 = [0u16; 16];
    for (i, v) in src16.iter_mut().enumerate() {
        *v = (i as u16 * 0x123).wrapping_add(0x55);
    }
    let mut dst16 = [0u16; 16];
    let ok16 =
        dma::mem2mem_copy_u16(dma::Dma1Channel::Ch2, &src16, &mut dst16).is_ok() && dst16 == src16;

    let mut src32 = [0u32; 8];
    for (i, v) in src32.iter_mut().enumerate() {
        *v = (i as u32 * 0x123456).wrapping_add(0xA5);
    }
    let mut dst32 = [0u32; 8];
    let ok32 =
        dma::mem2mem_copy_u32(dma::Dma1Channel::Ch3, &src32, &mut dst32).is_ok() && dst32 == src32;

    ok8 && ok16 && ok32
}

#[hasard_ch32::entry]
fn main() -> ! {
    rcc::enable_gpioa();
    swj_free_pa15();

    // PA15 onboard LED (active-low)
    let mut led = gpio::Pin::<0, 15>::new();
    led.configure(gpio::Mode::Output(gpio::Speed::Mhz2));
    led.set_high(); // off

    // PA8 optional external LED
    let mut pa8 = gpio::Pin::<0, 8>::new();
    pa8.configure(gpio::Mode::Output(gpio::Speed::Mhz2));
    pa8.set_low();

    let ok = run_dma_tests();

    let mut n: u32 = 0;
    loop {
        if ok {
            let on = n % 2 == 0;
            // PA15 is active-low
            if on {
                led.set_low();
                pa8.set_high();
            } else {
                led.set_high();
                pa8.set_low();
            }
            n = n.wrapping_add(1);
            delay_cycles(120_000);
        } else {
            // failure: both off
            led.set_high();
            pa8.set_low();
            delay_cycles(400_000);
        }
    }
}
