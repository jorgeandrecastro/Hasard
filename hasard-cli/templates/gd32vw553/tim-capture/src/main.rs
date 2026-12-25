#![no_std]
#![no_main]

//! TIMER1 input-capture demo (GD32VW553).
//! Captures edges on TIMER1_CH0 (PA0 AF1) and prints the raw counter value
//! over USART0. Wire a button/signal to PA0 (or jumper from a PWM pin).

use hasard_gd32vw553_hal::gpio::{Pin, PORT_A, PORT_B};
use hasard_gd32vw553_hal::pac;
use hasard_gd32vw553_hal::timer::{CaptureEdge, Timer1Capture};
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
    per.rcu.apb1en().modify(|_, w| w.usart0en().set_bit().timer1en().set_bit());

    // USART0: TX=PB15 AF8, RX=PA8 AF2.
    let _tx = Pin::<PORT_B, 15>::new().into_alternate_function(8);
    let _rx = Pin::<PORT_A, 8>::new().into_alternate_function(2);
    let mut uart = Usart0::new(per.usart0, UartConfig::new(115_200, INPUT_CLOCK_HZ));

    // TIMER1_CH0 on PA0, AF1.
    let _ch0 = Pin::<PORT_A, 0>::new().into_alternate_function(1);
    let cap: Timer1Capture<0> = Timer1Capture::new();
    cap.init(15_999, 0xFFFF_FFFF, CaptureEdge::Rising); // 1 kHz tick (16 MHz / 16000)

    uart.write_all(b"tim-capture ready (PA0 rising)\r\n");
    loop {
        if let Some(v) = cap.capture_blocking(2_000_000) {
            let mut h = [0u8; 8];
            hex8(v, &mut h);
            uart.write_all(b"cap=0x");
            uart.write_all(&h);
            uart.write_all(b"\r\n");
        }
    }
}
