#![no_std]
#![no_main]

//! USART0 DMA RX+TX echo (GD32VW553).
//! TX: DMA CH7/SUBPERI4. RX: DMA CH2/SUBPERI4 (GD32VW55x SDK mapping).
//! Type 4 chars on the serial console; they are echoed back via DMA TX.

use hasard_gd32vw553_hal::gpio::{Pin, PORT_A, PORT_B};
use hasard_gd32vw553_hal::pac;
use hasard_gd32vw553_hal::uart::{Config as UartConfig, Usart0};
use panic_halt as _;

const INPUT_CLOCK_HZ: u32 = 16_000_000;
// USART0 mapping (GD32VW55x SDK): TX = DMA CH7 / SUBPERI4, RX = DMA CH2 / SUBPERI4.
const USART0_TX_DMA_CH: u8 = 7;
const USART0_RX_DMA_CH: u8 = 2;
const USART0_SUBPERI: u8 = 4;

#[riscv_rt::entry]
fn main() -> ! {
    let per = pac::Peripherals::take().expect("peripherals already taken");

    per.rcu.apb1en().modify(|_, w| w.usart0en().set_bit());

    // USART0: TX=PB15 AF8, RX=PA8 AF2 (validated board wiring).
    let _tx = Pin::<PORT_B, 15>::new().into_alternate_function(8);
    let _rx = Pin::<PORT_A, 8>::new().into_alternate_function(2);

    let mut uart = Usart0::new(per.usart0, UartConfig::new(115_200, INPUT_CLOCK_HZ));

    let _ = uart.write_all_dma_blocking(USART0_TX_DMA_CH, USART0_SUBPERI, b"uart-dma-rx ready\r\n");
    let _ = uart.write_all_dma_blocking(USART0_TX_DMA_CH, USART0_SUBPERI, b"type 4 chars...\r\n");

    let mut buf = [0u8; 4];
    loop {
        // Blocks until 4 bytes received via DMA (SRAM buffer).
        if uart
            .read_exact_dma_blocking(USART0_RX_DMA_CH, USART0_SUBPERI, &mut buf)
            .is_ok()
        {
            let _ = uart.write_all_dma_blocking(USART0_TX_DMA_CH, USART0_SUBPERI, b"rx:");
            let _ = uart.write_all_dma_blocking(USART0_TX_DMA_CH, USART0_SUBPERI, &buf);
            let _ = uart.write_all_dma_blocking(USART0_TX_DMA_CH, USART0_SUBPERI, b"\r\n");
        } else {
            let _ = uart.write_all_dma_blocking(USART0_TX_DMA_CH, USART0_SUBPERI, b"rx err\r\n");
        }
    }
}
