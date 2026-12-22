#![no_std]
#![no_main]

use hasard_ch32::{dma, gpio, rcc, spi};
use panic_halt as _;

fn delay_cycles(mut n: u32) { while n > 0 { core::hint::spin_loop(); n -= 1; } }

fn swj_free_pa15() {
    rcc::enable_afio();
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

    let mut led = gpio::Pin::<0, 15>::new();
    led.configure(gpio::Mode::Output(gpio::Speed::Mhz2));
    led.set_high();
    let mut pa8 = gpio::Pin::<0, 8>::new();
    pa8.configure(gpio::Mode::Output(gpio::Speed::Mhz2));
    pa8.set_low();

    for _ in 0..2u8 { led.set_low(); pa8.set_high(); delay_cycles(40_000); led.set_high(); pa8.set_low(); delay_cycles(40_000); }

    let mut spi = spi::Spi::new_spi1(gpio::PA5::new(), gpio::PA6::new(), gpio::PA7::new(), spi::Config::default());

    let mut ok = true;
    let mut dma_err = false;
    let mut phase = 1u8; // 1 blocking sanity, 2 dma full-duplex

    // Phase 1: blocking loopback sanity check (needs PA7<->PA6).
    for k in 0..50u32 {
        phase = 1;
        let mut tx = [0u8; 16];
        let mut i = 0usize; while i < 16 { tx[i] = (k as u8).wrapping_mul(13).wrapping_add((i as u8).wrapping_mul(7)); i += 1; }
        let mut buf = tx;
        let res = embedded_hal::spi::SpiBus::transfer_in_place(&mut spi, &mut buf);
        match res {
            Ok(()) => { let mut j=0usize; while j<16 { if buf[j] != tx[j] { ok=false; break; } j+=1; } }
            Err(_) => { dma_err=true; ok=false; }
        }
        if !ok { break; }
    }

    // Phase 2: DMA full-duplex (SPI1 TX=CH3, RX=CH2).
    if ok {
        for k in 0..200u32 {
            phase = 2;
            let mut tx = [0u8; 32];
            let mut rx = [0xFFu8; 32];
            let mut i = 0usize; while i < 32 { tx[i] = (k as u8).wrapping_mul(13).wrapping_add((i as u8).wrapping_mul(7)); i += 1; }
            let r = spi.transfer_dma_blocking(&tx, &mut rx, dma::Dma1Channel::Ch3, dma::Dma1Channel::Ch2);
            match r {
                Ok(()) => { let mut j=0usize; while j<32 { if rx[j] != tx[j] { ok=false; break; } j+=1; } }
                Err(_) => { dma_err=true; ok=false; }
            }
            if !ok { break; }
        }
    }

    let mut t: u32 = 0;
    loop {
        if ok {
            let on = t % 2 == 0;
            if on { led.set_low(); pa8.set_high(); } else { led.set_high(); pa8.set_low(); }
            t = t.wrapping_add(1); delay_cycles(120_000);
        } else if phase == 1 {
            led.set_high(); pa8.set_high(); delay_cycles(30_000); pa8.set_low(); delay_cycles(30_000);
        } else if dma_err {
            let on = t % 2 == 0; if on { led.set_low(); } else { led.set_high(); } pa8.set_low(); t = t.wrapping_add(1); delay_cycles(80_000);
        } else {
            led.set_high(); pa8.set_high(); delay_cycles(40_000); pa8.set_low(); delay_cycles(40_000); pa8.set_high(); delay_cycles(40_000); pa8.set_low(); delay_cycles(300_000);
        }
    }
}
