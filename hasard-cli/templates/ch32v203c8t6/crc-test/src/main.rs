#![no_std]
#![no_main]

use hasard_ch32::{crc, gpio, rcc};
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

fn run_crc_tests() -> bool {
    let crc = crc::Crc::new();

    // Reset value
    let ok_reset = crc.read() == 0xFFFF_FFFF;

    // Single word
    crc.reset();
    let c1 = crc.feed_u32(0x1234_5678);
    let ok1 = c1 == 0xDF8A_8A2B;

    // Two words
    crc.reset();
    let c2 = crc.feed_u32s(&[0x1122_3344, 0x5566_7788]);
    let ok2 = c2 == 0xDABF_B5CD;

    // Byte helper (4 bytes = 0x12345678 LE)
    crc.reset();
    let c3 = crc.feed_bytes(&0x1234_5678u32.to_le_bytes());
    let ok3 = c3 == 0xDF8A_8A2B;

    // IDR roundtrip
    crc.write_idr(0xA5);
    let ok_idr = crc.read_idr() == 0xA5;

    ok_reset && ok1 && ok2 && ok3 && ok_idr
}

#[hasard_ch32::entry]
fn main() -> ! {
    rcc::enable_gpioa();
    swj_free_pa15();

    // PA15 onboard LED (active-low)
    let mut led = gpio::Pin::<0, 15>::new();
    led.configure(gpio::Mode::Output(gpio::Speed::Mhz2));
    led.set_high(); // off

    let ok = run_crc_tests();

    let mut n: u32 = 0;
    loop {
        if ok {
            let on = n % 2 == 0;
            if on {
                led.set_low();
            } else {
                led.set_high();
            }
            n = n.wrapping_add(1);
            delay_cycles(120_000);
        } else {
            // failure: led stays off
            led.set_high();
            delay_cycles(400_000);
        }
    }
}
