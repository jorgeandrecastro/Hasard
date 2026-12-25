#![no_std]
#![no_main]

//! TRNG demo (GD32VW553): prints hardware random 32-bit values over USART0.

use hasard_gd32vw553_hal::gpio::{Pin, PORT_A, PORT_B};
use hasard_gd32vw553_hal::pac;
use hasard_gd32vw553_hal::trng::Trng;
use hasard_gd32vw553_hal::uart::{Config as UartConfig, Usart0};
use panic_halt as _;

const INPUT_CLOCK_HZ: u32 = 16_000_000;

fn hex8(mut n: u32, buf: &mut [u8; 8]) {
    for i in (0..8).rev() {
        let d = (n & 0xF) as u8;
        buf[i] = if d < 10 { b'0' + d } else { b'a' + (d - 10) };
        n >>= 4;
    }
}

#[riscv_rt::entry]
fn main() -> ! {
    let per = pac::Peripherals::take().expect("peripherals already taken");
    per.rcu.apb1en().modify(|_, w| w.usart0en().set_bit());

    let _tx = Pin::<PORT_B, 15>::new().into_alternate_function(8);
    let _rx = Pin::<PORT_A, 8>::new().into_alternate_function(2);
    let mut uart = Usart0::new(per.usart0, UartConfig::new(115_200, INPUT_CLOCK_HZ));

    // TRNG kernel clock is PLLDIG / (TRNGCKDIV+1); bring up PLLDIG from IRC16M.
    let plldig_ok = Trng::enable_plldig_irc16m();
    Trng::set_clock_divider(15); // /16 -> 30MHz
    let mut trng = Trng::new(per.trng);

    uart.write_all(b"trng ready plldig=");
    uart.write_all(if plldig_ok { b"ok" } else { b"timeout" });
    uart.write_all(b"\r\n");

    loop {
        match trng.random_u32() {
            Ok(v) => {
                let mut h = [0u8; 8];
                hex8(v, &mut h);
                uart.write_all(b"rnd=0x");
                uart.write_all(&h);
                uart.write_all(b"\r\n");
            }
            Err(_) => uart.write_all(b"rnd=err\r\n"),
        }
        for _ in 0..800_000 { core::hint::spin_loop(); }
    }
}
