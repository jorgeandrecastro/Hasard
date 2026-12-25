#![no_std]
#![no_main]

//! USART0 DMA RX+TX echo (async, IRQ/waker, no busy-wait on DMA).
//! TX: DMA CH7/SUBPERI4. RX: DMA CH2/SUBPERI4. SRAM buffers only.

use hasard_executor::Spawner;
use hasard_gd32vw553_hal::gpio::{Pin, PORT_A, PORT_B};
use hasard_gd32vw553_hal::pac;
use hasard_gd32vw553_hal::time_driver::SysTimerDriver;
use hasard_gd32vw553_hal::uart::{Config as UartConfig, Usart0};
use hasard_time_driver::time_driver_impl;
use panic_halt as _;

const INPUT_CLOCK_HZ: u32 = 16_000_000;
const USART0_TX_DMA_CH: u8 = 7;
const USART0_RX_DMA_CH: u8 = 2;
const USART0_SUBPERI: u8 = 4;

time_driver_impl!(static TIME_DRIVER: SysTimerDriver = SysTimerDriver::new());

#[hasard_executor::main(entry = "hasard_gd32vw553_hal::entry")]
async fn main(_spawner: Spawner) {
    let per = pac::Peripherals::take().expect("peripherals already taken");
    TIME_DRIVER.init();
    per.rcu.apb1en().modify(|_, w| w.usart0en().set_bit());
    let _tx = Pin::<PORT_B, 15>::new().into_alternate_function(8);
    let _rx = Pin::<PORT_A, 8>::new().into_alternate_function(2);
    let mut uart = Usart0::new(per.usart0, UartConfig::new(115_200, INPUT_CLOCK_HZ));

    let _ = uart
        .write_all_dma(USART0_TX_DMA_CH, USART0_SUBPERI, b"uart-dma-async ready\r\n")
        .await;
    let _ = uart
        .write_all_dma(USART0_TX_DMA_CH, USART0_SUBPERI, b"type 4 chars...\r\n")
        .await;
    let mut buf = [0u8; 4];
    loop {
        if uart
            .read_exact_dma(USART0_RX_DMA_CH, USART0_SUBPERI, &mut buf)
            .await
            .is_ok()
        {
            let _ = uart
                .write_all_dma(USART0_TX_DMA_CH, USART0_SUBPERI, b"rx:")
                .await;
            let _ = uart
                .write_all_dma(USART0_TX_DMA_CH, USART0_SUBPERI, &buf)
                .await;
            let _ = uart
                .write_all_dma(USART0_TX_DMA_CH, USART0_SUBPERI, b"\r\n")
                .await;
        } else {
            let _ = uart
                .write_all_dma(USART0_TX_DMA_CH, USART0_SUBPERI, b"rx err\r\n")
                .await;
        }
    }
}
