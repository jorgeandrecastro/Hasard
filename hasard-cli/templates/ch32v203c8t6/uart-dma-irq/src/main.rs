#![no_std]
#![no_main]

use core::future::Future;
use core::pin::pin;
use core::task::{Context, Poll, Waker};

use hasard_ch32::{dma, gpio, rcc, uart};
use panic_halt as _;

fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    loop { if let Poll::Ready(output) = future.as_mut().poll(&mut context) { return output; } core::hint::spin_loop(); }
}

fn delay_cycles(mut n: u32) { while n > 0 { core::hint::spin_loop(); n -= 1; } }
fn swj_free_pa15() {
    rcc::enable_afio();
    unsafe { let pcfr1 = 0x4001_0004u32 as *mut u32; let mut v = core::ptr::read_volatile(pcfr1); v &= !(0b111 << 24); v |= 0b010 << 24; core::ptr::write_volatile(pcfr1, v); }
}

async fn run() -> ! {
    rcc::enable_gpioa();
    swj_free_pa15();

    let mut led = gpio::Pin::<0, 15>::new();
    led.configure(gpio::Mode::Output(gpio::Speed::Mhz2));
    led.set_high();
    let mut pa8 = gpio::Pin::<0, 8>::new();
    pa8.configure(gpio::Mode::Output(gpio::Speed::Mhz2));
    pa8.set_low();

    // USART1: PA9 TX, PA10 RX (default, 115200 8N1). REQUIRES jumper PA9 <-> PA10.
    let mut uart1 = uart::Uart1::new(gpio::PA9::new(), gpio::PA10::new(), uart::Config::new().baud(115_200)).unwrap();
    delay_cycles(200_000);

    let tx_pat = b"DMA-IRQ-OK-CH32";
    let mut rx_buf = [0u8; 15];
    let mut ok = true;
    for _ in 0..10 {
        rx_buf.fill(0);
        // USART1_TX = DMA1 CH4, USART1_RX = DMA1 CH5 (CH32V203)
        match uart1.duplex_dma_async(tx_pat, &mut rx_buf, dma::Dma1Channel::Ch4, dma::Dma1Channel::Ch5).await {
            Ok(()) => { if &rx_buf != tx_pat { ok = false; break; } }
            Err(_) => { ok = false; break; }
        }
        delay_cycles(20_000);
    }
    let irqs = dma::irq::irq_count(dma::Dma1Channel::Ch4) + dma::irq::irq_count(dma::Dma1Channel::Ch5);
    let all_ok = ok && irqs > 0;

    let (mut tx, _rx) = uart1.split();
    if all_ok { let _ = tx.write_dma_async(b"UART DMA IRQ OK\r\n", dma::Dma1Channel::Ch4).await; }
    else { let _ = tx.write_dma_blocking(b"UART DMA IRQ FAIL\r\n", dma::Dma1Channel::Ch4); }

    let mut t: u32 = 0;
    loop {
        if all_ok {
            let on = t % 2 == 0;
            if on { led.set_low(); pa8.set_high(); } else { led.set_high(); pa8.set_low(); }
            t = t.wrapping_add(1); delay_cycles(120_000);
        } else {
            led.set_high();
            pa8.set_high(); delay_cycles(40_000); pa8.set_low(); delay_cycles(40_000);
            pa8.set_high(); delay_cycles(40_000); pa8.set_low(); delay_cycles(300_000);
        }
    }
}

#[hasard_ch32::entry]
fn main() -> ! { block_on(run()) }
