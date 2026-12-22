//! USART1 driver for CH32V203 (PA9 = TX, PA10 = RX): blocking and cooperative
//! async, 8 data bits, optional parity, 1 or 2 stop bits.
//!
//! ```rust,ignore
//! let (mut tx, mut rx) = Uart1::new(pa9, pa10, Config::new().baud(115_200))?.split();
//! tx.write_all(b"AT\r\n")?;
//! tx.flush()?;
//! let n = rx.read_async(&mut buf).await?;
//! ```
//!
//! # Reading
//!
//! The USART has no FIFO: one byte of buffer, one byte every ~39 us at
//! 256 000 baud. Once a first byte is there, `read_*` therefore spins in a
//! tight loop (it does not yield) and collects the whole burst, until the
//! line goes idle (IDLE flag), the buffer is full, or an error shows up. Do
//! your parsing after the read returns, never between bytes.
//!
//! # Errors
//!
//! Overrun, framing, noise and parity errors are reported, never ignored.
//! The faulty byte is discarded (reading it is what clears the flag in
//! hardware). If good bytes were already copied when an error shows up, they
//! are returned first and the error is reported by the next call: the flag
//! stays set until then.
//!
//! One narrow hardware race remains: if a new byte overruns the receiver
//! between our status read and our data read, the data read can clear ORE
//! without us seeing it. Prevent it by polling often enough (or by adding
//! DMA / an interrupt-fed ring buffer).
//!
//! # Lifetime
//!
//! Only one `Uart1` can exist. The USART is switched off when both halves
//! are dropped, and can then be created again.
//!
//! # Async
//!
//! Without `uart-irq`, async methods poll cooperatively (they wake themselves):
//! correct with any executor but keep the CPU awake while waiting.
//!
//! With the `uart-irq` feature, RX/TX waits are interrupt-driven (PFIC
//! `USART1` IRQ): the task registers a waker, arms the relevant USART
//! interrupt, and sleeps until the handler wakes it (like `i2c-irq`).

use core::fmt;
use core::future::poll_fn;
use core::hint::spin_loop;
use core::sync::atomic::{AtomicU8, Ordering};
use core::task::Poll;

use crate::gpio::{Mode, PA9, PA10, Pull, Speed};
use crate::pac::USART1;
use crate::pac::usart::Usart;

#[path = "uart_baud.rs"]
mod baud;

/// Parity bit. With parity the frame is 8 data bits + parity (M = 1).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Parity {
    None,
    Even,
    Odd,
}

/// Number of stop bits.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StopBits {
    One,
    Two,
}

/// UART configuration. Default: 115200 baud, 8N1, PCLK2 = 8 MHz.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub struct Config {
    pub baud: u32,
    /// APB2 clock feeding USART1, in Hz. Must match the real clock tree.
    pub pclk2_hz: u32,
    pub parity: Parity,
    pub stop_bits: StopBits,
}

impl Config {
    pub const fn new() -> Self {
        Self {
            baud: 115_200,
            pclk2_hz: 8_000_000,
            parity: Parity::None,
            stop_bits: StopBits::One,
        }
    }

    #[must_use]
    pub const fn baud(mut self, baud: u32) -> Self {
        self.baud = baud;
        self
    }

    #[must_use]
    pub const fn pclk2_hz(mut self, hz: u32) -> Self {
        self.pclk2_hz = hz;
        self
    }

    #[must_use]
    pub const fn parity(mut self, parity: Parity) -> Self {
        self.parity = parity;
        self
    }

    #[must_use]
    pub const fn stop_bits(mut self, stop_bits: StopBits) -> Self {
        self.stop_bits = stop_bits;
        self
    }
}

impl Default for Config {
    fn default() -> Self {
        Self::new()
    }
}

/// UART errors.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    /// A byte arrived before the previous one was read: bytes were lost.
    Overrun,
    /// A stop bit was not where expected (often a baud rate mismatch).
    Framing,
    /// Noise detected on the line.
    Noise,
    /// Parity check failed.
    Parity,
    /// Baud rate that cannot be produced (more than 1 % off, or out of range).
    InvalidConfig,
    /// `Uart1` already exists.
    AlreadyInUse,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Error::Overrun => "RX overrun",
            Error::Framing => "framing error",
            Error::Noise => "noise error",
            Error::Parity => "parity error",
            Error::InvalidConfig => "invalid configuration",
            Error::AlreadyInUse => "USART1 already in use",
        })
    }
}

impl core::error::Error for Error {}

/// Safety bound for the burst loop: iterations without a new byte and
/// without the IDLE flag before the read gives up and returns what it has.
#[cfg(not(feature = "uart-irq"))]
const BURST_SPINS: u32 = 2_000;

/// Number of live halves (0, 1 or 2). Guards against two `Uart1` at once and
/// decides when the peripheral is switched off.
static LIVE_HALVES: AtomicU8 = AtomicU8::new(0);
#[cfg(feature = "uart-irq")]
const USART1_IRQ: u16 = 53;

#[cfg(feature = "uart-irq")]
mod irq {
    use super::Error;
    use crate::pac::USART1 as UART;
    use core::cell::RefCell;
    use core::sync::atomic::{AtomicU32, Ordering};
    use core::task::{Context, Waker};
    use critical_section::Mutex;

    const RX_BUF_SIZE: usize = 256;

    struct RxRing {
        buf: [u8; RX_BUF_SIZE],
        head: usize,
        tail: usize,
        err: Option<Error>,
    }
    impl RxRing {
        const fn new() -> Self {
            Self {
                buf: [0; RX_BUF_SIZE],
                head: 0,
                tail: 0,
                err: None,
            }
        }
        fn push(&mut self, b: u8) {
            let next = (self.head + 1) % RX_BUF_SIZE;
            if next == self.tail {
                // overflow: drop oldest byte
                self.tail = (self.tail + 1) % RX_BUF_SIZE;
                self.err = Some(Error::Overrun);
            }
            self.buf[self.head] = b;
            self.head = next;
        }
        fn pop(&mut self) -> Option<u8> {
            if self.head == self.tail {
                return None;
            }
            let b = self.buf[self.tail];
            self.tail = (self.tail + 1) % RX_BUF_SIZE;
            Some(b)
        }
        fn take_err(&mut self) -> Option<Error> {
            self.err.take()
        }
        fn has_data_or_err(&self) -> bool {
            self.head != self.tail || self.err.is_some()
        }
    }

    static RX_WAKER: Mutex<RefCell<Option<Waker>>> = Mutex::new(RefCell::new(None));
    static TX_WAKER: Mutex<RefCell<Option<Waker>>> = Mutex::new(RefCell::new(None));
    static RX_RING: Mutex<RefCell<RxRing>> = Mutex::new(RefCell::new(RxRing::new()));
    static IRQ_COUNT: AtomicU32 = AtomicU32::new(0);

    pub(super) fn irq_count() -> u32 {
        IRQ_COUNT.load(Ordering::Relaxed)
    }
    pub(super) fn pop_byte() -> Option<u8> {
        critical_section::with(|cs| RX_RING.borrow_ref_mut(cs).pop())
    }
    pub(super) fn take_err() -> Option<Error> {
        critical_section::with(|cs| RX_RING.borrow_ref_mut(cs).take_err())
    }
    pub(super) fn has_data_or_err() -> bool {
        critical_section::with(|cs| RX_RING.borrow_ref(cs).has_data_or_err())
    }

    pub(super) fn arm_rx() {
        UART.ctlr1().modify(|v| {
            v.set_rxneie(true);
            v.set_peie(true);
            v.set_idleie(true);
        });
    }
    pub(super) fn arm_txe() {
        UART.ctlr1().modify(|v| v.set_txeie(true));
    }
    pub(super) fn arm_tc() {
        UART.ctlr1().modify(|v| v.set_tcie(true));
    }
    pub(super) fn disarm_txe() {
        UART.ctlr1().modify(|v| v.set_txeie(false));
    }
    pub(super) fn disarm_tc() {
        UART.ctlr1().modify(|v| v.set_tcie(false));
    }

    fn reg_rx_waker(cx: &Context<'_>) {
        critical_section::with(|cs| {
            let mut slot = RX_WAKER.borrow_ref_mut(cs);
            match &*slot {
                Some(w) if w.will_wake(cx.waker()) => {}
                _ => *slot = Some(cx.waker().clone()),
            }
        });
    }
    fn reg_tx_waker(cx: &Context<'_>) {
        critical_section::with(|cs| {
            let mut slot = TX_WAKER.borrow_ref_mut(cs);
            match &*slot {
                Some(w) if w.will_wake(cx.waker()) => {}
                _ => *slot = Some(cx.waker().clone()),
            }
        });
    }

    pub(super) fn wait_rx(cx: &Context<'_>) {
        reg_rx_waker(cx);
        arm_rx();
    }
    pub(super) fn wait_txe(cx: &Context<'_>) {
        reg_tx_waker(cx);
        arm_txe();
    }
    pub(super) fn wait_tc(cx: &Context<'_>) {
        reg_tx_waker(cx);
        arm_tc();
    }

    fn wake_rx() {
        critical_section::with(|cs| {
            if let Some(w) = RX_WAKER.borrow_ref_mut(cs).take() {
                w.wake();
            }
        });
    }
    fn wake_tx() {
        critical_section::with(|cs| {
            if let Some(w) = TX_WAKER.borrow_ref_mut(cs).take() {
                w.wake();
            }
        });
    }

    fn on_interrupt() {
        IRQ_COUNT.fetch_add(1, Ordering::Relaxed);
        let s = UART.statr().read();
        let rxne = s.rxne();
        let ore = s.ore();
        let fe = s.fe();
        let ne = s.ne();
        let pe = s.pe();
        let idle = s.idle();
        let txe = s.txe();
        let tc = s.tc();

        if rxne || ore || fe || ne || pe {
            critical_section::with(|cs| {
                let mut ring = RX_RING.borrow_ref_mut(cs);
                while UART.statr().read().rxne() {
                    let b = UART.datar().read().dr() as u8;
                    ring.push(b);
                }
                let s2 = UART.statr().read();
                if s2.ore() || s2.fe() || s2.ne() || s2.pe() {
                    let _ = UART.datar().read();
                    if ring.err.is_none() {
                        ring.err = Some(if s2.ore() {
                            Error::Overrun
                        } else if s2.fe() {
                            Error::Framing
                        } else if s2.ne() {
                            Error::Noise
                        } else {
                            Error::Parity
                        });
                    }
                }
            });
        }
        if idle {
            // Clear IDLE: read SR then DR.
            let _ = UART.statr().read();
            let _ = UART.datar().read();
        }

        // TX/TC are one-shot; RX IRQs stay armed (ring-buffer mode).
        UART.ctlr1().modify(|v| {
            if txe {
                v.set_txeie(false);
            }
            if tc {
                v.set_tcie(false);
            }
        });

        if rxne || ore || fe || ne || pe || idle {
            wake_rx();
        }
        if txe || tc {
            wake_tx();
        }
    }

    #[unsafe(no_mangle)]
    extern "C" fn USART1() {
        on_interrupt();
    }
}

/// Called when a half is dropped; the last one stops the USART.
fn release() {
    if LIVE_HALVES.fetch_sub(1, Ordering::AcqRel) == 1 {
        USART1.ctlr1().modify(|v| {
            v.set_ue(false);
            v.set_te(false);
            v.set_re(false);
        });
    }
}

/// Both halves of USART1.
pub struct Uart1<TX = PA9, RX = PA10> {
    tx: Uart1Tx<TX>,
    rx: Uart1Rx<RX>,
}

/// Transmitting half.
pub struct Uart1Tx<TX = PA9> {
    _pin: TX,
    regs: Usart,
}

/// Receiving half.
pub struct Uart1Rx<RX = PA10> {
    _pin: RX,
    #[cfg_attr(feature = "uart-irq", allow(dead_code))]
    regs: Usart,
}

impl<TX: TxPin, RX: RxPin> Uart1<TX, RX> {
    /// Configures USART1 on its default pins (no remap).
    ///
    /// # Errors
    ///
    /// [`Error::InvalidConfig`] if the baud rate cannot be produced within
    /// 1 %; [`Error::AlreadyInUse`] if a `Uart1` is still alive.
    pub fn new(mut tx: TX, mut rx: RX, config: Config) -> Result<Self, Error> {
        // Everything that can fail comes before any hardware access.
        let divider = baud::divider(config.pclk2_hz, config.baud).ok_or(Error::InvalidConfig)?;
        LIVE_HALVES
            .compare_exchange(0, 2, Ordering::AcqRel, Ordering::Acquire)
            .map_err(|_| Error::AlreadyInUse)?;

        crate::rcc::enable_usart1();
        crate::pac::RCC.apb2pcenr().modify(|v| v.set_afioen(true));
        crate::pac::AFIO.pcfr1().modify(|v| v.set_usart1_rm(false));
        TX::configure(&mut tx);
        RX::configure(&mut rx);

        let regs = USART1;
        regs.ctlr1().write(|_| {}); // UE = 0, everything off
        regs.ctlr2().write(|v| {
            v.set_stop(match config.stop_bits {
                StopBits::One => 0b00,
                StopBits::Two => 0b10,
            })
        });
        regs.ctlr3().write(|_| {}); // no DMA, no hardware flow control, no IRQ
        regs.brr().write(|v| {
            v.set_div_mantissa(divider.mantissa);
            v.set_div_fraction(divider.fraction);
        });
        regs.ctlr1().write(|v| {
            v.set_m(config.parity != Parity::None); // 8 data + parity = 9 bits
            v.set_pce(config.parity != Parity::None);
            v.set_ps(config.parity == Parity::Odd);
            v.set_re(true);
            v.set_te(true);
            v.set_ue(true);
        });
        #[cfg(feature = "uart-irq")]
        {
            crate::interrupt::enable(USART1_IRQ);
        }
        // Drop whatever the line produced while it was being connected.
        let _ = regs.statr().read();
        let _ = regs.datar().read();

        Ok(Self {
            tx: Uart1Tx { _pin: tx, regs },
            rx: Uart1Rx { _pin: rx, regs },
        })
    }

    /// Splits into two halves that can be moved to different tasks.
    pub fn split(self) -> (Uart1Tx<TX>, Uart1Rx<RX>) {
        (self.tx, self.rx)
    }

    /// Borrows both halves.
    pub fn split_mut(&mut self) -> (&mut Uart1Tx<TX>, &mut Uart1Rx<RX>) {
        (&mut self.tx, &mut self.rx)
    }
}

impl<TX> Drop for Uart1Tx<TX> {
    fn drop(&mut self) {
        release();
    }
}

impl<RX> Drop for Uart1Rx<RX> {
    fn drop(&mut self) {
        release();
    }
}

impl<TX, RX> Uart1<TX, RX> {
    /// Blocking DMA loopback/duplex (TX M->P on `tx_ch`, RX P->M on `rx_ch`) over the same USART.
    ///
    /// Arms RX DMA, then TX DMA, waits for both. Useful for PA9(TX)->PA10(RX) loopback tests.
    /// Typical CH32V203 mapping: USART1_TX=DMA1 CH4, USART1_RX=DMA1 CH5.
    pub fn duplex_dma_blocking(
        &mut self,
        tx_buf: &[u8],
        rx_buf: &mut [u8],
        tx_ch: crate::dma::Dma1Channel,
        rx_ch: crate::dma::Dma1Channel,
    ) -> Result<(), Error> {
        let n = tx_buf.len().min(rx_buf.len());
        if n == 0 {
            return Ok(());
        }
        // Drain stale RXNE/error flags before a fresh fixed-length transfer.
        let st = self.tx.regs.statr().read();
        if st.rxne() || st.ore() || st.fe() || st.ne() || st.pe() {
            let _ = self.tx.regs.datar().read();
        }
        self.tx.flush()?;
        let dr = self.tx.regs.datar().as_ptr() as u32;
        self.tx.regs.ctlr3().modify(|v| {
            v.set_dmat(true);
            v.set_dmar(true);
        });
        let res = unsafe { crate::dma::duplex_u8(rx_ch, tx_ch, dr, &tx_buf[..n], &mut rx_buf[..n]) };
        self.tx.regs.ctlr3().modify(|v| {
            v.set_dmat(false);
            v.set_dmar(false);
        });
        let st = self.tx.regs.statr().read();
        if st.ore() || st.fe() || st.ne() || st.pe() {
            let _ = self.tx.regs.datar().read();
            return Err(if st.ore() {
                Error::Overrun
            } else if st.fe() {
                Error::Framing
            } else if st.ne() {
                Error::Noise
            } else {
                Error::Parity
            });
        }
        self.tx.flush()?;
        res.map_err(|_| Error::Overrun)
    }

    /// Async DMA duplex (RX P->M + TX M->P) over the same USART. Requires `dma-irq`.
    ///
    /// Typical CH32V203 mapping: USART1_TX=DMA1 CH4, USART1_RX=DMA1 CH5.
    #[cfg(feature = "dma-irq")]
    pub async fn duplex_dma_async(
        &mut self,
        tx_buf: &[u8],
        rx_buf: &mut [u8],
        tx_ch: crate::dma::Dma1Channel,
        rx_ch: crate::dma::Dma1Channel,
    ) -> Result<(), Error> {
        let n = tx_buf.len().min(rx_buf.len());
        if n == 0 { return Ok(()); }
        let st = self.tx.regs.statr().read();
        if st.rxne() || st.ore() || st.fe() || st.ne() || st.pe() {
            let _ = self.tx.regs.datar().read();
        }
        self.tx.flush_async().await?;
        let dr = self.tx.regs.datar().as_ptr() as u32;
        self.tx.regs.ctlr3().modify(|v| { v.set_dmat(true); v.set_dmar(true); });
        let res = unsafe { crate::dma::irq::duplex_u8_async(rx_ch, tx_ch, dr, &tx_buf[..n], &mut rx_buf[..n]).await };
        self.tx.regs.ctlr3().modify(|v| { v.set_dmat(false); v.set_dmar(false); });
        let st = self.tx.regs.statr().read();
        if st.ore() || st.fe() || st.ne() || st.pe() {
            let _ = self.tx.regs.datar().read();
            return Err(if st.ore() { Error::Overrun } else if st.fe() { Error::Framing } else if st.ne() { Error::Noise } else { Error::Parity });
        }
        self.tx.flush_async().await?;
        res.map_err(|_| Error::Overrun)
    }
}

impl<TX> Uart1Tx<TX> {
    /// Writes one byte if the data register is free.
    fn try_write_byte(&mut self, byte: u8) -> bool {
        if self.regs.statr().read().txe() {
            self.regs.datar().write(|v| v.set_dr(byte as u16));
            true
        } else {
            false
        }
    }

    /// Writes all bytes (blocking), then waits for the last one to leave.
    pub fn write_all(&mut self, bytes: &[u8]) -> Result<(), Error> {
        for &byte in bytes {
            while !self.try_write_byte(byte) {
                spin_loop();
            }
        }
        self.flush()
    }

    /// Waits until the last byte has been fully shifted out.
    pub fn flush(&mut self) -> Result<(), Error> {
        while !self.regs.statr().read().tc() {
            spin_loop();
        }
        Ok(())
    }

    /// Blocking DMA write (USART TX via DMA1 memory->peripheral).
    ///
    /// Typical CH32V203 mapping: USART1_TX=DMA1 CH4, USART2_TX=CH7, USART3_TX=CH2.
    pub fn write_dma_blocking(&mut self, bytes: &[u8], dma_channel: crate::dma::Dma1Channel) -> Result<(), Error> {
        if bytes.is_empty() { return Ok(()); }
        self.flush()?;
        let dr = self.regs.datar().as_ptr() as u32;
        self.regs.ctlr3().modify(|v| v.set_dmat(true));
        let res = unsafe { crate::dma::write_u8_to_periph(dma_channel, dr, bytes) };
        self.regs.ctlr3().modify(|v| v.set_dmat(false));
        // wait last byte shifted out
        self.flush()?;
        res.map_err(|_| Error::Overrun)
    }

    /// Async DMA write (USART TX via DMA1 TC/TE IRQ). Requires `dma-irq`.
    ///
    /// Typical CH32V203 mapping: USART1_TX=DMA1 CH4, USART2_TX=CH7, USART3_TX=CH2.
    #[cfg(feature = "dma-irq")]
    pub async fn write_dma_async(&mut self, bytes: &[u8], dma_channel: crate::dma::Dma1Channel) -> Result<(), Error> {
        if bytes.is_empty() { return Ok(()); }
        self.flush_async().await?;
        let dr = self.regs.datar().as_ptr() as u32;
        self.regs.ctlr3().modify(|v| v.set_dmat(true));
        let res = unsafe { crate::dma::irq::write_u8_to_periph_async(dma_channel, dr, bytes).await };
        self.regs.ctlr3().modify(|v| v.set_dmat(false));
        self.flush_async().await?;
        res.map_err(|_| Error::Overrun)
    }

    /// `true` if the next byte can be written without waiting.
    pub fn write_ready(&mut self) -> bool {
        self.regs.statr().read().txe()
    }

    /// Writes at least one byte (the USART has no FIFO: one at a time).
    /// Returns 0 only for an empty `buf`. Cancel-safe.
    pub async fn write_async(&mut self, buf: &[u8]) -> Result<usize, Error> {
        let Some(&first) = buf.first() else {
            return Ok(0);
        };
        poll_fn(|cx| {
            if self.try_write_byte(first) {
                #[cfg(feature = "uart-irq")]
                irq::disarm_txe();
                Poll::Ready(Ok(1))
            } else {
                #[cfg(feature = "uart-irq")]
                {
                    irq::wait_txe(cx);
                }
                #[cfg(not(feature = "uart-irq"))]
                {
                    cx.waker().wake_by_ref();
                }
                Poll::Pending
            }
        })
        .await
    }

    /// Writes every byte, then waits for the end of the transmission.
    /// If dropped midway, the bytes already sent stay sent.
    pub async fn write_all_async(&mut self, mut bytes: &[u8]) -> Result<(), Error> {
        while !bytes.is_empty() {
            let n = self.write_async(bytes).await?;
            bytes = &bytes[n..];
        }
        self.flush_async().await
    }

    /// Async [`flush`](Self::flush).
    pub async fn flush_async(&mut self) -> Result<(), Error> {
        poll_fn(|cx| {
            if self.regs.statr().read().tc() {
                #[cfg(feature = "uart-irq")]
                irq::disarm_tc();
                Poll::Ready(Ok(()))
            } else {
                #[cfg(feature = "uart-irq")]
                {
                    irq::wait_tc(cx);
                }
                #[cfg(not(feature = "uart-irq"))]
                {
                    cx.waker().wake_by_ref();
                }
                Poll::Pending
            }
        })
        .await
    }
}

impl<TX> fmt::Write for Uart1Tx<TX> {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.write_all(s.as_bytes()).map_err(|_| fmt::Error)
    }
}

impl<RX> Uart1Rx<RX> {
    /// Number of USART1 IRQ handler entries observed (requires `uart-irq`).
    pub fn irq_count(&self) -> u32 {
        #[cfg(feature = "uart-irq")]
        {
            return irq::irq_count();
        }
        #[cfg(not(feature = "uart-irq"))]
        {
            0
        }
    }

    /// Copies the bytes that are ready into `buf`.
    ///
    /// `Ok(None)`: nothing yet. `Ok(Some(n))`: `n >= 1` bytes copied.
    /// `Err`: a receive error was pending and has been cleared.
    fn try_read(&mut self, buf: &mut [u8]) -> Result<Option<usize>, Error> {
        #[cfg(feature = "uart-irq")]
        {
            let mut n = 0;
            while n < buf.len() {
                if let Some(b) = irq::pop_byte() {
                    buf[n] = b;
                    n += 1;
                } else {
                    break;
                }
            }
            if n > 0 {
                return Ok(Some(n));
            }
            if let Some(e) = irq::take_err() {
                return Err(e);
            }
            return Ok(None);
        }
        #[cfg(not(feature = "uart-irq"))]
        {
            let mut n = 0;
            let mut spins = 0u32;
            while n < buf.len() {
                let status = self.regs.statr().read();
                if status.ore() || status.fe() || status.ne() || status.pe() {
                    if n > 0 {
                        // Good bytes first; the flag stays set for the next call.
                        break;
                    }
                    // Reading DATAR after STATR clears the flags (and drops the byte).
                    let _ = self.regs.datar().read();
                    return Err(if status.ore() {
                        Error::Overrun
                    } else if status.fe() {
                        Error::Framing
                    } else if status.ne() {
                        Error::Noise
                    } else {
                        Error::Parity
                    });
                }
                if status.rxne() {
                    buf[n] = self.regs.datar().read().dr() as u8; // 8 data bits; drops the parity bit
                    n += 1;
                    spins = 0;
                    continue;
                }
                // No byte ready. Nothing received yet: let the caller wait.
                // Otherwise a burst is under way: keep spinning (no yielding, no
                // parsing) until the line goes idle, so that the one-byte receive
                // register is emptied before the next byte arrives.
                if n == 0 || status.idle() || spins >= BURST_SPINS {
                    break;
                }
                spins += 1;
            }
            Ok((n > 0).then_some(n))
        }
    }

    /// Blocking DMA read (USART RX via DMA1 peripheral->memory).
    ///
    /// Reads exactly `buf.len()` bytes into `buf`. Arms USART DMAR and waits for DMA TC.
    /// Typical CH32V203 mapping: USART1_RX=DMA1 CH5, USART2_RX=CH6, USART3_RX=CH3.
    ///
    /// Note: drains stale RX/error flags before starting; do not use together with
    /// `uart-irq` RX buffering (IRQ would race the DMA on DR).
    pub fn read_dma_blocking(&mut self, buf: &mut [u8], dma_channel: crate::dma::Dma1Channel) -> Result<(), Error> {
        if buf.is_empty() {
            return Ok(());
        }
        // Drain stale RXNE/error flags before a fresh fixed-length transfer.
        let st = self.regs.statr().read();
        if st.rxne() || st.ore() || st.fe() || st.ne() || st.pe() {
            let _ = self.regs.datar().read();
        }
        let dr = self.regs.datar().as_ptr() as u32;
        self.regs.ctlr3().modify(|v| v.set_dmar(true));
        let res = unsafe { crate::dma::read_u8_from_periph(dma_channel, dr, buf) };
        self.regs.ctlr3().modify(|v| v.set_dmar(false));
        let st = self.regs.statr().read();
        if st.ore() || st.fe() || st.ne() || st.pe() {
            let _ = self.regs.datar().read();
            return Err(if st.ore() {
                Error::Overrun
            } else if st.fe() {
                Error::Framing
            } else if st.ne() {
                Error::Noise
            } else {
                Error::Parity
            });
        }
        res.map_err(|_| Error::Overrun)
    }

    /// Async DMA read (USART RX via DMA1 TC/TE IRQ). Requires `dma-irq`.
    ///
    /// Reads exactly `buf.len()` bytes. Typical CH32V203 mapping: USART1_RX=DMA1 CH5.
    /// Note: drains stale RX/error flags before starting; do not use with `uart-irq` RX buffering.
    #[cfg(feature = "dma-irq")]
    pub async fn read_dma_async(&mut self, buf: &mut [u8], dma_channel: crate::dma::Dma1Channel) -> Result<(), Error> {
        if buf.is_empty() { return Ok(()); }
        let st = self.regs.statr().read();
        if st.rxne() || st.ore() || st.fe() || st.ne() || st.pe() {
            let _ = self.regs.datar().read();
        }
        let dr = self.regs.datar().as_ptr() as u32;
        self.regs.ctlr3().modify(|v| v.set_dmar(true));
        let res = unsafe { crate::dma::irq::read_u8_from_periph_async(dma_channel, dr, buf).await };
        self.regs.ctlr3().modify(|v| v.set_dmar(false));
        let st = self.regs.statr().read();
        if st.ore() || st.fe() || st.ne() || st.pe() {
            let _ = self.regs.datar().read();
            return Err(if st.ore() { Error::Overrun } else if st.fe() { Error::Framing } else if st.ne() { Error::Noise } else { Error::Parity });
        }
        res.map_err(|_| Error::Overrun)
    }

    /// `true` if a read would complete at once (data or a pending error).
    pub fn read_ready(&mut self) -> bool {
        #[cfg(feature = "uart-irq")]
        {
            return irq::has_data_or_err();
        }
        #[cfg(not(feature = "uart-irq"))]
        {
            let s = self.regs.statr().read();
            s.rxne() || s.ore() || s.fe() || s.ne() || s.pe()
        }
    }

    /// Blocks until at least one byte (or an error) is available.
    pub fn read_blocking(&mut self, buf: &mut [u8]) -> Result<usize, Error> {
        if buf.is_empty() {
            return Ok(0);
        }
        loop {
            if let Some(n) = self.try_read(buf)? {
                return Ok(n);
            }
            spin_loop();
        }
    }

    /// Async [`read_blocking`](Self::read_blocking). Cancel-safe.
    /// With `uart-irq` bytes are buffered in an ISR ring; without it bytes are
    /// pulled directly from the data register.
    pub async fn read_async(&mut self, buf: &mut [u8]) -> Result<usize, Error> {
        if buf.is_empty() {
            return Ok(0);
        }
        poll_fn(|cx| {
            #[cfg(feature = "uart-irq")]
            {
                // drain ring
                let mut n = 0;
                while n < buf.len() {
                    if let Some(b) = irq::pop_byte() {
                        buf[n] = b;
                        n += 1;
                    } else {
                        break;
                    }
                }
                if n > 0 {
                    return Poll::Ready(Ok(n));
                }
                if let Some(e) = irq::take_err() {
                    return Poll::Ready(Err(e));
                }
                irq::wait_rx(cx);
                return Poll::Pending;
            }
            #[cfg(not(feature = "uart-irq"))]
            {
                match self.try_read(buf) {
                    Ok(Some(n)) => Poll::Ready(Ok(n)),
                    Ok(None) => {
                        cx.waker().wake_by_ref();
                        Poll::Pending
                    }
                    Err(e) => Poll::Ready(Err(e)),
                }
            }
        })
        .await
    }
}

pub trait TxPin: Sized {
    fn configure(tx: &mut Self);
}

pub trait RxPin: Sized {
    fn configure(rx: &mut Self);
}

impl TxPin for PA9 {
    fn configure(tx: &mut Self) {
        tx.configure(Mode::AlternatePushPull(Speed::Mhz50));
    }
}

impl RxPin for PA10 {
    fn configure(rx: &mut Self) {
        // Pull-up: an idle line is high, and a floating pin would otherwise
        // produce noise and framing errors.
        rx.configure(Mode::Input(Pull::Up));
    }
}
