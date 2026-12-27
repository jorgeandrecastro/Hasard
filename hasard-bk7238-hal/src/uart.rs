//! Polling UART2 writer (log output on P0/P1) and UART1 helper
//! (P11/P10 bootloader console).
//!
//! Configuration mirrors the SDK `uart_hw_init`: baud divider
//! `26 MHz / baud - 1`, 8-bit data, no parity, 1 stop bit, FIFO
//! thresholds from the SDK header. Writes poll `TX_FIFO_EMPTY` in
//! `FIFO_STATUS`. Clock mux/gate handling lives in [`enable_clocks`];
//! pin routing is `Pin::into_uart2_tx/rx`.

use core::fmt;

use crate::pac;

/// UART2 peripheral clock (26 MHz XTAL mux selection, as in the SDK).
pub const UART2_CLOCK_HZ: u32 = 26_000_000;

const TX_FIFO_EMPTY: u32 = 1 << 17;
const TIMEOUT_POLLS: u32 = 2_000_000;

/// Enable UART2 clocks in ICU (26 MHz mux, power-up, APB gate open).
pub fn enable_clocks(icu: &pac::Icu) {
    icu.peri_clk_mux().modify(|_r, w| w.peri_clk_uart2().set_bit());
    icu.peri_clk_pwd().modify(|_r, w| w.pwd_uart2_clk().clear_bit());
    icu.peri_clk_gating()
        .modify(|_r, w| w.clkgate_disable_uart2_apb().clear_bit());
}

/// Enable UART1 clocks for the P11/P10 bootloader console.
pub fn enable_uart1_clocks(icu: &pac::Icu) {
    icu.peri_clk_mux().modify(|_r, w| w.peri_clk_uart1().set_bit());
    icu.peri_clk_pwd().modify(|_r, w| w.pwd_uart1_clk().clear_bit());
    icu.peri_clk_gating()
        .modify(|_r, w| w.clkgate_disable_uart1_apb().clear_bit());
}

/// Polling UART2 transmitter (also usable for RX reads).
pub struct Uart2 {
    uart: pac::Uart2,
}

/// Polling UART1 transmitter (bootloader console on P11/P10).
pub struct Uart1 {
    uart: pac::Uart1,
}

/// UART2 errors.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    /// TX FIFO never drained within the poll budget.
    Timeout,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("uart timeout")
    }
}

impl Uart2 {
    pub fn new(uart: pac::Uart2, baud: u32) -> Self {
        let div = UART2_CLOCK_HZ / baud.max(1);
        uart.config().write(|w| {
            w.uart_tx_enable().set_bit();
            w.uart_rx_enable().set_bit();
            w.uart_irda().clear_bit();
            unsafe { w.uart_data_len().bits(0x3) };
            w.uart_par_en().clear_bit();
            w.uart_par_odd_mode().clear_bit();
            w.uart_stop_len_2().clear_bit();
            unsafe { w.uart_clk_divid().bits(((div - 1) & 0x1FFF) as u16) }
        });
        // SDK thresholds: TX 0x40, RX 0x40, stop-detect 32.
        uart.fifo_config().write(|w| {
            unsafe { w.tx_fifo_threshold().bits(0x40) };
            unsafe { w.rx_fifo_threshold().bits(0x40) };
            unsafe { w.rx_stop_detect_time().bits(0x0) }
        });
        uart.flow_config().write(|w| unsafe { w.bits(0) });
        uart.wake_config().write(|w| unsafe { w.bits(0) });
        Self { uart }
    }

    fn tx_ready(&self) -> Result<(), Error> {
        for _ in 0..TIMEOUT_POLLS {
            if self.uart.fifo_status().read().bits() & TX_FIFO_EMPTY != 0 {
                return Ok(());
            }
            core::hint::spin_loop();
        }
        Err(Error::Timeout)
    }

    pub fn write_byte(&mut self, byte: u8) -> Result<(), Error> {
        self.tx_ready()?;
        self.uart.fifo_port().write(|w| unsafe { w.bits(u32::from(byte)) });
        Ok(())
    }

    pub fn write_all(&mut self, bytes: &[u8]) -> Result<(), Error> {
        for &b in bytes {
            self.write_byte(b)?;
        }
        Ok(())
    }
}

impl fmt::Write for Uart2 {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.write_all(s.as_bytes()).map_err(|_| fmt::Error)
    }
}

impl Uart1 {
    pub fn new(uart: pac::Uart1, baud: u32) -> Self {
        let div = UART2_CLOCK_HZ / baud.max(1);
        uart.config().write(|w| {
            w.uart_tx_enable().set_bit();
            w.uart_rx_enable().set_bit();
            w.uart_irda().clear_bit();
            unsafe { w.uart_data_len().bits(0x3) };
            w.uart_par_en().clear_bit();
            w.uart_par_odd_mode().clear_bit();
            w.uart_stop_len_2().clear_bit();
            unsafe { w.uart_clk_divid().bits(((div - 1) & 0x1FFF) as u16) }
        });
        uart.fifo_config().write(|w| {
            unsafe { w.tx_fifo_threshold().bits(0x40) };
            unsafe { w.rx_fifo_threshold().bits(0x40) };
            unsafe { w.rx_stop_detect_time().bits(0x0) }
        });
        uart.flow_config().write(|w| unsafe { w.bits(0) });
        uart.wake_config().write(|w| unsafe { w.bits(0) });
        Self { uart }
    }

    fn tx_ready(&self) -> Result<(), Error> {
        for _ in 0..TIMEOUT_POLLS {
            if self.uart.fifo_status().read().bits() & TX_FIFO_EMPTY != 0 {
                return Ok(());
            }
            core::hint::spin_loop();
        }
        Err(Error::Timeout)
    }

    pub fn write_byte(&mut self, byte: u8) -> Result<(), Error> {
        self.tx_ready()?;
        self.uart.fifo_port().write(|w| unsafe { w.bits(u32::from(byte)) });
        Ok(())
    }

    pub fn write_all(&mut self, bytes: &[u8]) -> Result<(), Error> {
        for &b in bytes {
            self.write_byte(b)?;
        }
        Ok(())
    }
}

impl fmt::Write for Uart1 {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.write_all(s.as_bytes()).map_err(|_| fmt::Error)
    }
}
