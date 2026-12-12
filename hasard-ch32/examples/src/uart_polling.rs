#![no_std]
#![no_main]

use core::fmt::Write;

use hasard_ch32::{
    entry,
    gpio::{PA9, PA10},
    uart::{Config, Uart1},
};
use panic_halt as _;

#[entry]
fn main() -> ! {
    let (mut tx, _rx) = Uart1::new(PA9::new(), PA10::new(), Config::default())
        .expect("USART1 PA9/PA10")
        .split();

    loop {
        let _ = writeln!(tx, "CH32V203 UART1 polling");
        for _ in 0..2_000_000 {
            core::hint::spin_loop();
        }
    }
}
