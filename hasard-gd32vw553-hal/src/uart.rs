//! Blocking UART driver for the GD32VW553 `USART0`/`UART1`/`UART2`, with
//! interrupt-driven async transfers behind the `uart-irq` feature
//! (without it, async methods poll cooperatively, like the CH32 HAL).
//!
//! 8N1 transfers configured from the peripheral input clock:
//! oversampling by 16, divider `INTDIV`/`FRADIV` (UQ12.4) computed like the
//! SPL. Pin routing (alternate function, clocks) is the caller's job: enable
//! the USART clock in RCU and route TX/RX with
//! [`crate::gpio::Pin::into_alternate_function`] before constructing the
//! driver. This HAL does not configure the clock tree.

use core::fmt;
use core::ops::Deref;

#[cfg(feature = "uart-irq")]
use core::future::poll_fn;
#[cfg(feature = "uart-irq")]
use core::task::{Poll, Waker};

use crate::pac;

/// STAT bit positions (GD32VW55x SPL `gd32vw55x_usart.h`).
const STAT_ORERR: u32 = 1 << 3;
const STAT_RBNE: u32 = 1 << 5;
#[cfg(feature = "uart-irq")]
const STAT_TC: u32 = 1 << 6;
#[cfg(feature = "uart-irq")]
const STAT_TBE: u32 = 1 << 7;

/// UART error.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    /// Receiver overrun: a byte was lost before it could be read.
    Overrun,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Error::Overrun => "uart overrun",
        })
    }
}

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

/// A USART/UART instance register block with known interrupt vector.
pub trait Instance: Deref<Target = pac::usart0::RegisterBlock> {
    /// Interrupt vector (TX/RX/error sources share one line).
    const IRQ: crate::pac::interrupt::ExternalInterrupt;
    /// Interrupt handler for this instance (masks sources, then wakes).
    #[cfg(feature = "uart-irq")]
    const HANDLER: crate::interrupt::Handler;
}

impl Instance for pac::Usart0 {
    const IRQ: crate::pac::interrupt::ExternalInterrupt = crate::pac::interrupt::ExternalInterrupt::USART0;
    #[cfg(feature = "uart-irq")]
    const HANDLER: crate::interrupt::Handler = usart0_irq_wake;
}

impl Instance for pac::Uart1 {
    const IRQ: crate::pac::interrupt::ExternalInterrupt = crate::pac::interrupt::ExternalInterrupt::UART1;
    #[cfg(feature = "uart-irq")]
    const HANDLER: crate::interrupt::Handler = uart1_irq_wake;
}

impl Instance for pac::Uart2 {
    const IRQ: crate::pac::interrupt::ExternalInterrupt = crate::pac::interrupt::ExternalInterrupt::UART2;
    #[cfg(feature = "uart-irq")]
    const HANDLER: crate::interrupt::Handler = uart2_irq_wake;
}

impl<R> Uart<R>
where
    R: Instance,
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

        #[cfg(feature = "uart-irq")]
        {
            // Sources start masked and are armed by `park` at each wait
            // (the handler masks them again before waking, so a level
            // source cannot re-trap in a storm).
            crate::interrupt::bind(R::IRQ, R::HANDLER, crate::interrupt::Priority::DEFAULT);
        }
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

    /// Reads exactly `buf.len()` bytes using DMA channel `ch` (blocking).
    ///
    /// `subperi` selects the DMA sub-peripheral request. `buf` must be in
    /// SRAM (DMA writes memory addresses; flash is not DMA-writable as a
    /// target here and not meaningful for RX anyway). Arms USART `DENR`,
    /// waits for DMA full transfer, then clears `DENR`.
    pub fn read_exact_dma_blocking(&mut self, ch: u8, subperi: u8, buf: &mut [u8]) -> Result<(), crate::dma::DmaError> {
        if buf.is_empty() {
            return Ok(());
        }
        let ptr = buf.as_ptr() as u32;
        let in_sram = ptr >= 0x2000_0000 && ptr < 0x2005_0000;
        if !in_sram {
            // Fall back to CPU polling for non-SRAM destinations.
            for b in buf.iter_mut() {
                *b = self.read_byte();
            }
            return Ok(());
        }
        // RDATA is at offset 0x24 in the USART register block.
        let periph_addr = (&*self.regs as *const pac::usart0::RegisterBlock as u32) + 0x24;
        let mut off = 0usize;
        while off < buf.len() {
            let n = core::cmp::min(buf.len() - off, u16::MAX as usize);
            // SAFETY: buf slice is SRAM and valid for the blocking transfer; periph is USART RDATA.
            unsafe {
                crate::dma::start(
                    ch,
                    crate::dma::DmaConfig {
                        direction: crate::dma::Direction::PeripheralToMemory,
                        periph_addr,
                        memory_addr: buf.as_mut_ptr().add(off) as u32,
                        len: n as u16,
                        periph_width: crate::dma::Width::Byte,
                        memory_width: crate::dma::Width::Byte,
                        periph_inc: false,
                        memory_inc: true,
                        subperi,
                    },
                )?;
            }
            self.regs.ctl2().modify(|_, w| w.denr().set_bit());
            let r = crate::dma::wait(ch);
            self.regs.ctl2().modify(|_, w| w.denr().clear_bit());
            r?;
            off += n;
        }
        Ok(())
    }

    /// Writes all of `data`, polling per byte.
    pub fn write_all(&mut self, data: &[u8]) {
        for &b in data {
            self.write_byte(b);
        }
    }

    /// Writes all of `data` using DMA channel `ch` (blocking).
    ///
    /// `subperi` selects the DMA sub-peripheral request (GD32VW55x
    /// examples: USART0 TX = CH7 / SUBPERI4). Waits for DMA full
    /// transfer then UART TC (last byte shifted out). Copies through a
    /// small SRAM bounce buffer because DMA reads memory addresses
    /// (flash-resident slices are not DMA-readable on this MCU).
    pub fn write_all_dma_blocking(&mut self, ch: u8, subperi: u8, data: &[u8]) -> Result<(), crate::dma::DmaError> {
        if data.is_empty() {
            return Ok(());
        }
        // TDATA is at offset 0x28 in the USART register block (USART0/1/2 share layout).
        let periph_addr = (&*self.regs as *const pac::usart0::RegisterBlock as u32) + 0x28;
        let mut off = 0usize;
        while off < data.len() {
            let mut bounce = [0u8; 64];
            let n = core::cmp::min(bounce.len(), data.len() - off);
            bounce[..n].copy_from_slice(&data[off..off + n]);
            // Configure+enable DMA channel, then arm USART DMA request (matches SPL order).
            // SAFETY: bounce is SRAM and valid for the blocking transfer; periph is USART TDATA.
            unsafe {
                crate::dma::start(
                    ch,
                    crate::dma::DmaConfig {
                        direction: crate::dma::Direction::MemoryToPeripheral,
                        periph_addr,
                        memory_addr: bounce.as_ptr() as u32,
                        len: n as u16,
                        periph_width: crate::dma::Width::Byte,
                        memory_width: crate::dma::Width::Byte,
                        periph_inc: false,
                        memory_inc: true,
                        subperi,
                    },
                )?;
            }
            self.regs.ctl2().modify(|_, w| w.dent().set_bit());
            let r = crate::dma::wait(ch);
            self.regs.ctl2().modify(|_, w| w.dent().clear_bit());
            r?;
            off += n;
        }
        Ok(())
    }

    /// Async (DMA IRQ) write of `data` using DMA channel `ch` (USART0 TX = CH7/SUBPERI4).
    /// Copies through SRAM bounce buffer (DMA cannot read flash). Requires `dma-irq`.
    #[cfg(feature = "dma-irq")]
    pub async fn write_all_dma(&mut self, ch: u8, subperi: u8, data: &[u8]) -> Result<(), crate::dma::DmaError> {
        if data.is_empty() {
            return Ok(());
        }
        let periph_addr = (&*self.regs as *const pac::usart0::RegisterBlock as u32) + 0x28;
        let mut off = 0usize;
        while off < data.len() {
            let mut bounce = [0u8; 64];
            let n = core::cmp::min(bounce.len(), data.len() - off);
            bounce[..n].copy_from_slice(&data[off..off + n]);
            unsafe {
                crate::dma::start(
                    ch,
                    crate::dma::DmaConfig {
                        direction: crate::dma::Direction::MemoryToPeripheral,
                        periph_addr,
                        memory_addr: bounce.as_ptr() as u32,
                        len: n as u16,
                        periph_width: crate::dma::Width::Byte,
                        memory_width: crate::dma::Width::Byte,
                        periph_inc: false,
                        memory_inc: true,
                        subperi,
                    },
                )?;
            }
            self.regs.ctl2().modify(|_, w| w.dent().set_bit());
            let r = crate::dma::wait_async(ch).await;
            self.regs.ctl2().modify(|_, w| w.dent().clear_bit());
            r?;
            off += n;
        }
        Ok(())
    }

    /// Async (DMA IRQ) read of exactly `buf.len()` bytes (USART0 RX = CH2/SUBPERI4).
    /// `buf` must be in SRAM. Requires `dma-irq`.
    #[cfg(feature = "dma-irq")]
    pub async fn read_exact_dma(&mut self, ch: u8, subperi: u8, buf: &mut [u8]) -> Result<(), crate::dma::DmaError> {
        if buf.is_empty() {
            return Ok(());
        }
        let ptr = buf.as_ptr() as u32;
        let in_sram = ptr >= 0x2000_0000 && ptr < 0x2005_0000;
        if !in_sram {
            for b in buf.iter_mut() {
                *b = self.read_byte();
            }
            return Ok(());
        }
        let periph_addr = (&*self.regs as *const pac::usart0::RegisterBlock as u32) + 0x24;
        let mut off = 0usize;
        while off < buf.len() {
            let n = core::cmp::min(buf.len() - off, u16::MAX as usize);
            unsafe {
                crate::dma::start(
                    ch,
                    crate::dma::DmaConfig {
                        direction: crate::dma::Direction::PeripheralToMemory,
                        periph_addr,
                        memory_addr: buf.as_mut_ptr().add(off) as u32,
                        len: n as u16,
                        periph_width: crate::dma::Width::Byte,
                        memory_width: crate::dma::Width::Byte,
                        periph_inc: false,
                        memory_inc: true,
                        subperi,
                    },
                )?;
            }
            self.regs.ctl2().modify(|_, w| w.denr().set_bit());
            let r = crate::dma::wait_async(ch).await;
            self.regs.ctl2().modify(|_, w| w.denr().clear_bit());
            r?;
            off += n;
        }
        Ok(())
    }
    fn stat_bits(&self) -> u32 {
        self.regs.stat().read().bits()
    }

    /// Parks the current task on the UART interrupt waker and (re-)arms
    /// the TX/RX/error interrupt sources the handler masks.
    #[cfg(feature = "uart-irq")]
    fn park(&self, waker: &Waker) {
        self.regs.ctl0().modify(|_r, w| {
            w.tbeie().set_bit();
            w.rbneie().set_bit();
            w.perrie().set_bit()
        });
        critical_section::with(|cs| {
            *UART_WAKER.borrow(cs).borrow_mut() = Some(waker.clone());
        });
    }

    /// Waits until any STAT bit in `mask` is set (overrun is reported
    /// for receive waits). With `uart-irq`, parks on the interrupt;
    /// without it, callers use the cooperative polling paths below.
    #[cfg(feature = "uart-irq")]
    async fn wait_flag_async(&self, mask: u32) -> Result<(), Error> {
        poll_fn(|cx| {
            self.park(cx.waker());
            let st = self.stat_bits();
            if mask & STAT_RBNE != 0 && st & STAT_ORERR != 0 {
                self.regs.intc().write(|w| w.orec().set_bit());
                Poll::Ready(Err(Error::Overrun))
            } else if st & mask != 0 {
                Poll::Ready(Ok(()))
            } else {
                Poll::Pending
            }
        })
        .await
    }

    /// Waits for transmit-buffer space and writes all bytes.
    pub async fn write_async(&mut self, data: &[u8]) -> Result<(), Error> {
        for &byte in data {
            #[cfg(feature = "uart-irq")]
            self.wait_flag_async(STAT_TBE).await?;
            #[cfg(not(feature = "uart-irq"))]
            while self.regs.stat().read().tbe().bit_is_clear() {}
            self.regs.tdata().write(|w| unsafe { w.tdata().bits(u16::from(byte)) });
        }
        Ok(())
    }

    /// Waits for at least one received byte, then drains what is
    /// available into `buf`, returning the number of bytes copied.
    pub async fn read_async(&mut self, buf: &mut [u8]) -> Result<usize, Error> {
        #[cfg(feature = "uart-irq")]
        self.wait_flag_async(STAT_RBNE).await?;
        #[cfg(not(feature = "uart-irq"))]
        while self.regs.stat().read().rbne().bit_is_clear() {}
        let mut n = 0;
        for slot in buf.iter_mut() {
            let st = self.stat_bits();
            if st & STAT_ORERR != 0 {
                self.regs.intc().write(|w| w.orec().set_bit());
                return Err(Error::Overrun);
            }
            if st & STAT_RBNE == 0 {
                break;
            }
            *slot = self.regs.rdata().read().rdata().bits() as u8;
            n += 1;
        }
        Ok(n)
    }

    /// Waits until the last byte has fully left the shift register.
    pub async fn flush_async(&mut self) -> Result<(), Error> {
        #[cfg(feature = "uart-irq")]
        self.wait_flag_async(STAT_TC).await?;
        #[cfg(not(feature = "uart-irq"))]
        while self.regs.stat().read().tc().bit_is_clear() {}
        Ok(())
    }
}

/// Waker parked by the in-flight async transfer (single slot: one
/// transfer at a time, like the I2C IRQ driver).
#[cfg(feature = "uart-irq")]
static UART_WAKER: critical_section::Mutex<core::cell::RefCell<Option<Waker>>> =
    critical_section::Mutex::new(core::cell::RefCell::new(None));

/// Masks the UART interrupt sources (handler side, before waking, so
/// a level source cannot re-trap in a storm while the task is parked
/// out; `park` re-arms them at the next wait).
#[cfg(feature = "uart-irq")]
fn mask_uart_ints(regs: &pac::usart0::RegisterBlock) {
    regs.ctl0().modify(|_r, w| {
        w.tbeie().clear_bit();
        w.rbneie().clear_bit();
        w.perrie().clear_bit()
    });
}

#[cfg(feature = "uart-irq")]
fn wake_parked() {
    let waker = critical_section::with(|cs| UART_WAKER.borrow(cs).borrow_mut().take());
    if let Some(waker) = waker {
        waker.wake();
    }
}

/// USART0 interrupt handler: mask sources, then wake the transfer.
#[cfg(feature = "uart-irq")]
extern "C" fn usart0_irq_wake() {
    // SAFETY: fixed-address MMIO peripheral; steal() only builds the handle.
    let regs = unsafe { pac::Usart0::steal() };
    mask_uart_ints(&regs);
    wake_parked();
}

/// UART1 interrupt handler (see `usart0_irq_wake`).
#[cfg(feature = "uart-irq")]
extern "C" fn uart1_irq_wake() {
    // SAFETY: fixed-address MMIO peripheral; steal() only builds the handle.
    let regs = unsafe { pac::Uart1::steal() };
    mask_uart_ints(&regs);
    wake_parked();
}

/// UART2 interrupt handler (see `usart0_irq_wake`).
#[cfg(feature = "uart-irq")]
extern "C" fn uart2_irq_wake() {
    // SAFETY: fixed-address MMIO peripheral; steal() only builds the handle.
    let regs = unsafe { pac::Uart2::steal() };
    mask_uart_ints(&regs);
    wake_parked();
}

impl<R> fmt::Write for Uart<R>
where
    R: Instance,
{
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.write_all(s.as_bytes());
        Ok(())
    }
}
