//! Blocking UART driver for the GD32VW553 `USART0`/`UART1`/`UART2`.
//!
//! 8N1 polling transfers configured from the peripheral input clock:
//! oversampling by 16, divider `INTDIV`/`FRADIV` (UQ12.4) computed like the
//! SPL. Pin routing (alternate function, clocks) is the caller's job: enable
//! the USART clock in RCU and route TX/RX with
//! [`crate::gpio::Pin::into_alternate_function`] before constructing the
//! driver. This HAL does not configure the clock tree.

use core::fmt;
use core::ops::Deref;

use crate::pac;

/// Blocking UART8N1 driver over a USART/UART peripheral.
pub struct Uart<R> {
    regs: R,
}

/// UART configuration.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Config {
    /// Baud rate in bit/s.
    pub baudrate: u32,
    /// Frequency of the clock feeding the USART (APB clock), in Hz.
    pub input_clock_hz: u32,
}

impl Config {
    /// Configuration for `baudrate` from an `input_clock_hz` peripheral clock.
    pub const fn new(baudrate: u32, input_clock_hz: u32) -> Self {
        Self {
            baudrate,
            input_clock_hz,
        }
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            baudrate: 115_200,
            input_clock_hz: 16_000_000,
        }
    }
}

/// `USART0` (full USART with modem control), APB1.
pub type Usart0 = Uart<pac::Usart0>;
/// `UART1`, APB1.
pub type Uart1 = Uart<pac::Uart1>;
/// `UART2`, APB2.
pub type Uart2 = Uart<pac::Uart2>;

impl<R> Uart<R>
where
    R: Deref<Target = pac::usart0::RegisterBlock>,
{
    /// Creates and configures the UART (8N1, oversampling 16, TX+RX enabled).
    ///
    /// # Panics
    ///
    /// Panics if `baudrate` is 0.
    pub fn new(regs: R, config: Config) -> Self {
        assert!(config.baudrate != 0, "baudrate must be nonzero");
        let uart = Self { regs };

        uart.regs.ctl0().modify(|_r, w| {
            w.uen().clear_bit();
            w.wl().clear_bit(); // 8-bit word
            w.pcen().clear_bit(); // no parity
            w.pm().clear_bit();
            w.men().clear_bit();
            w.ovsmod().clear_bit(); // oversample by 16
            w
        });
        uart.regs.ctl1().modify(|_r, w| unsafe { w.stb().bits(0) }); // 1 stop bit

        // Divider in UQ12.4: raw = round(clk / baud) = round(clk / (16 * baud) * 16).
        let raw =
            ((u64::from(config.input_clock_hz) + u64::from(config.baudrate) / 2) / u64::from(config.baudrate)) as u32;
        let intdiv = (raw >> 4) & 0xFFF;
        let fradiv = raw & 0xF;
        uart.regs.baud().write(|w| unsafe {
            w.intdiv().bits(intdiv as u16);
            w.fradiv().bits(fradiv as u8)
        });

        uart.regs.ctl0().modify(|_r, w| {
            w.ten().set_bit();
            w.ren().set_bit();
            w.uen().set_bit()
        });

        // Wait then clear IDLEF, as in the SPL init sequence.
        while uart.regs.stat().read().idlef().bit_is_set() {}
        uart.regs.stat().modify(|_r, w| w.idlef().clear_bit());
        uart
    }

    /// Writes one byte, polling until the transmit buffer is empty.
    pub fn write_byte(&mut self, byte: u8) {
        while self.regs.stat().read().tbe().bit_is_clear() {}
        self.regs.tdata().write(|w| unsafe { w.tdata().bits(u16::from(byte)) });
    }

    /// Reads one byte, polling until a byte is received.
    pub fn read_byte(&mut self) -> u8 {
        while self.regs.stat().read().rbne().bit_is_clear() {}
        self.regs.rdata().read().rdata().bits() as u8
    }

    /// Writes all of `data`, polling per byte.
    pub fn write_all(&mut self, data: &[u8]) {
        for &b in data {
            self.write_byte(b);
        }
    }
}

impl<R> fmt::Write for Uart<R>
where
    R: Deref<Target = pac::usart0::RegisterBlock>,
{
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.write_all(s.as_bytes());
        Ok(())
    }
}
