#![no_std]
#![no_main]

use hasard_ch32::{dma, gpio, rcc, spi};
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

    // SPI1: PA5=SCK, PA6=MISO, PA7=MOSI. Optional loopback PA7<->PA6.
    let mut spi = spi::Spi::new_spi1(
        gpio::PA5::new(),
        gpio::PA6::new(),
        gpio::PA7::new(),
        spi::Config::default(),
    );

    // SPI1_TX uses DMA1 channel 3 on CH32V203.
    let pattern: [u8; 32] = {
        let mut b = [0u8; 32];
        let mut i = 0;
        while i < 32 {
            b[i] = (i as u8).wrapping_mul(9).wrapping_add(1);
            i += 1;
        }
        b
    };

    let mut ok = true;
    for _ in 0..50u32 {
        if spi
            .write_dma_blocking(&pattern, dma::Dma1Channel::Ch3)
            .is_err()
        {
            ok = false;
            break;
        }
        delay_cycles(5_000);
    }

    let mut n: u32 = 0;
    loop {
        if ok {
            let on = n % 2 == 0;
            if on {
                led.set_low(); // active-low
                pa8.set_high();
            } else {
                led.set_high();
                pa8.set_low();
            }
            n = n.wrapping_add(1);
            delay_cycles(120_000);
        } else {
            // failure: PA15 off, PA8 fast double-blink
            led.set_high();
            pa8.set_high();
            delay_cycles(40_000);
            pa8.set_low();
            delay_cycles(40_000);
            pa8.set_high();
            delay_cycles(40_000);
            pa8.set_low();
            delay_cycles(300_000);
        }
    }
}
