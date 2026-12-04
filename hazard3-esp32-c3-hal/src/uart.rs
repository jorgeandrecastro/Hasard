//! UART driver for the ESP32-C3 (controller `UART1`; `UART0` is left to the
//! console).
//!
//! ```rust,ignore
//! use embedded_io_async::{Read as _, Write as _};
//! use hazard3_esp32_c3_hal::uart::{Config, Uart1};
//!
//! // new(tx, rx, config): TX on GPIO4, RX on GPIO5.
//! let (mut tx, mut rx) = Uart1::new(4, 5, Config::default())?.split();
//! tx.write_all(b"AT\r\n").await?;
//! tx.flush().await?;
//! let n = rx.read(&mut buf).await?;
//! ```
//!
//! # Reading
//!
//! `read` does not need to know the length in advance. It returns the bytes
//! received as soon as one of these happens: the line stays idle for
//! [`Config::rx_idle_timeout`] characters, the FIFO reaches
//! [`Config::rx_full_threshold`], or the buffer can be filled (checked each
//! time the task is woken).
//!
//! Dropping a `read` future loses no data: bytes leave the FIFO only when the
//! future completes.
//!
//! # Errors
//!
//! Bytes with a framing or parity error are discarded by the hardware. The
//! error is returned once, then reading goes on with the good bytes. After an
//! overrun the RX FIFO is emptied.
//!
//! # Features
//!
//! With `uart-irq` the async methods are interrupt-driven (`UART1`). Without
//! it they poll cooperatively. The blocking and `nb` methods never use
//! interrupts.
//!
//! Only one `Uart1` should exist at a time.

use core::fmt;
use core::future::{Future, poll_fn};
use core::hint::spin_loop;
use core::pin::pin;
use core::task::{Context, Poll};

use embedded_hal_async::delay::DelayNs;
use embedded_hal_nb::{nb, serial as nb_serial};

use crate::pac;

#[path = "uart_baud.rs"]
mod baud;

/// Size of the hardware TX and RX FIFOs.
const FIFO_LEN: usize = 128;
/// Highest usable GPIO number on the ESP32-C3.
const MAX_PIN: u8 = 21;
/// GPIO matrix signal index of U1RXD (input) and U1TXD (output).
const SIG_U1: u8 = 9;
/// Largest RX idle timeout, in characters: the register holds 1023 bit times
/// and the longest character is 12 bits.
const MAX_IDLE_CHARS: u8 = 85;
/// TX FIFO level under which the "FIFO empty" interrupt fires.
const TX_EMPTY_THRESHOLD: u16 = 32;

const INT_RX_FULL: u32 = 1 << 0;
const INT_TX_EMPTY: u32 = 1 << 1;
const INT_PARITY: u32 = 1 << 2;
const INT_FRAMING: u32 = 1 << 3;
const INT_OVERFLOW: u32 = 1 << 4;
const INT_BREAK: u32 = 1 << 7;
const INT_RX_IDLE: u32 = 1 << 8;
const INT_TX_DONE: u32 = 1 << 14;
const INT_RX_ERRORS: u32 = INT_PARITY | INT_FRAMING | INT_OVERFLOW | INT_BREAK;
const INT_RX_ALL: u32 = INT_RX_FULL | INT_RX_IDLE | INT_RX_ERRORS;
#[cfg(feature = "uart-irq")]
const INT_TX_ALL: u32 = INT_TX_EMPTY | INT_TX_DONE;

/// Number of data bits per character.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DataBits {
    Five,
    Six,
    Seven,
    Eight,
}

/// Parity bit.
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
    OnePointFive,
    Two,
}

/// UART configuration. Default: 115200 baud, 8N1.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub struct Config {
    /// Baud rate, up to 5 000 000. Default: 115 200.
    pub baud: u32,
    /// Default: 8.
    pub data_bits: DataBits,
    /// Default: none.
    pub parity: Parity,
    /// Default: 1.
    pub stop_bits: StopBits,
    /// RX FIFO level that completes a read (1 ..= 127). Default: 64.
    pub rx_full_threshold: u8,
    /// Idle time that completes a read, in characters (1 ..= 85). Default: 10.
    pub rx_idle_timeout: u8,
}

impl Config {
    /// Default configuration, usable in `const`.
    pub const fn new() -> Self {
        Self {
            baud: 115_200,
            data_bits: DataBits::Eight,
            parity: Parity::None,
            stop_bits: StopBits::One,
            rx_full_threshold: 64,
            rx_idle_timeout: 10,
        }
    }

    #[must_use]
    pub const fn baud(mut self, baud: u32) -> Self {
        self.baud = baud;
        self
    }

    #[must_use]
    pub const fn data_bits(mut self, data_bits: DataBits) -> Self {
        self.data_bits = data_bits;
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

    #[must_use]
    pub const fn rx_full_threshold(mut self, bytes: u8) -> Self {
        self.rx_full_threshold = bytes;
        self
    }

    #[must_use]
    pub const fn rx_idle_timeout(mut self, characters: u8) -> Self {
        self.rx_idle_timeout = characters;
        self
    }

    /// Length of one character on the wire, in bit times.
    fn char_bits(&self) -> u16 {
        let data = 5 + self.data_bits as u16;
        let parity = (self.parity != Parity::None) as u16;
        let stop = if self.stop_bits == StopBits::One { 1 } else { 2 };
        1 + data + parity + stop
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
    /// A stop bit was not where expected (often a baud rate mismatch).
    Framing,
    /// Parity check failed.
    Parity,
    /// The RX FIFO overflowed: bytes were lost.
    Overrun,
    /// The line was held low for longer than a character.
    Break,
    /// [`Uart1Rx::read_with_timeout`] expired.
    Timeout,
    /// Invalid pin or configuration.
    InvalidArgument,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Error::Framing => "framing error",
            Error::Parity => "parity error",
            Error::Overrun => "RX FIFO overrun",
            Error::Break => "break detected",
            Error::Timeout => "timeout",
            Error::InvalidArgument => "invalid argument",
        })
    }
}

impl core::error::Error for Error {}

impl embedded_io::Error for Error {
    fn kind(&self) -> embedded_io::ErrorKind {
        use embedded_io::ErrorKind;
        match self {
            Error::Framing | Error::Parity => ErrorKind::InvalidData,
            Error::Timeout => ErrorKind::TimedOut,
            Error::InvalidArgument => ErrorKind::InvalidInput,
            Error::Overrun | Error::Break => ErrorKind::Other,
        }
    }
}

impl nb_serial::Error for Error {
    fn kind(&self) -> nb_serial::ErrorKind {
        use nb_serial::ErrorKind;
        match self {
            Error::Framing => ErrorKind::FrameFormat,
            Error::Parity => ErrorKind::Parity,
            Error::Overrun => ErrorKind::Overrun,
            Error::Break | Error::Timeout | Error::InvalidArgument => ErrorKind::Other,
        }
    }
}

fn regs() -> pac::UART1 {
    unsafe { pac::UART1::steal() }
}

/// Latches the configuration into the UART core clock domain.
fn sync_regs() {
    let uart = regs();
    uart.id().modify(|_, w| {
        w.high_speed().clear_bit();
        w.reg_update().set_bit()
    });
    while uart.id().read().reg_update().bit_is_set() {
        spin_loop();
    }
}

fn clear_interrupts(bits: u32) {
    regs().int_clr().write(|w| unsafe { w.bits(bits) });
}

fn reset_rx_fifo() {
    regs().conf0().modify(|_, w| w.rxfifo_rst().set_bit());
    sync_regs();
    regs().conf0().modify(|_, w| w.rxfifo_rst().clear_bit());
    sync_regs();
}

fn rx_count() -> usize {
    regs().status().read().rxfifo_cnt().bits() as usize
}

fn tx_space() -> usize {
    FIFO_LEN.saturating_sub(regs().status().read().txfifo_cnt().bits() as usize)
}

fn tx_idle() -> bool {
    let uart = regs();
    uart.status().read().txfifo_cnt().bits() == 0 && uart.fsm_status().read().st_utx_out().bits() == 0
}

/// Pushes as many bytes as the TX FIFO accepts.
fn fill_tx(data: &[u8]) -> usize {
    let n = tx_space().min(data.len());
    for &byte in &data[..n] {
        regs().fifo().write(|w| unsafe { w.rxfifo_rd_byte().bits(byte) });
    }
    n
}

/// Returns the pending receive error, if any, and clears it.
fn take_rx_error() -> Option<Error> {
    let raw = regs().int_raw().read().bits() & INT_RX_ERRORS;
    if raw == 0 {
        return None;
    }
    clear_interrupts(raw);
    if raw & INT_OVERFLOW != 0 {
        reset_rx_fifo();
        Some(Error::Overrun)
    } else if raw & INT_BREAK != 0 {
        // A break also raises a framing error: report it only once.
        clear_interrupts(INT_FRAMING | INT_PARITY);
        Some(Error::Break)
    } else if raw & INT_FRAMING != 0 {
        Some(Error::Framing)
    } else {
        Some(Error::Parity)
    }
}

/// Waits until `ready` returns a value, sleeping on the interrupts `bits`.
///
/// `ready` must clear any stale flag among `bits` when it returns `None`.
async fn wait<T>(side: Side, bits: u32, irq: bool, mut ready: impl FnMut() -> Option<T>) -> T {
    // Masks the interrupts again, also when the future is dropped.
    let _guard = Disarm(side);
    poll_fn(|cx| {
        if let Some(value) = ready() {
            return Poll::Ready(value);
        }
        #[cfg(feature = "uart-irq")]
        if irq {
            irq::arm(side, bits, cx.waker());
            return Poll::Pending;
        }
        let _ = (bits, irq);
        cx.waker().wake_by_ref();
        Poll::Pending
    })
    .await
}

#[derive(Clone, Copy)]
enum Side {
    Tx,
    Rx,
}

struct Disarm(Side);

impl Drop for Disarm {
    fn drop(&mut self) {
        #[cfg(feature = "uart-irq")]
        irq::disarm(self.0);
        #[cfg(not(feature = "uart-irq"))]
        let _ = self.0;
    }
}

/// Runs a polling future to completion (blocking methods).
fn block_on<F: Future>(fut: F) -> F::Output {
    let mut fut = pin!(fut);
    let mut cx = Context::from_waker(core::task::Waker::noop());
    loop {
        if let Poll::Ready(value) = fut.as_mut().poll(&mut cx) {
            return value;
        }
        spin_loop();
    }
}

/// Transmitting half of [`Uart1`].
pub struct Uart1Tx {
    _private: (),
}

impl Uart1Tx {
    async fn write_inner(&mut self, data: &[u8], irq: bool) -> usize {
        if data.is_empty() {
            return 0;
        }
        wait(Side::Tx, INT_TX_EMPTY, irq, || {
            // Clear before checking, so that no event can be missed.
            clear_interrupts(INT_TX_EMPTY);
            match fill_tx(data) {
                0 => None,
                n => Some(n),
            }
        })
        .await
    }

    async fn flush_inner(&mut self, irq: bool) {
        wait(Side::Tx, INT_TX_DONE, irq, || {
            clear_interrupts(INT_TX_DONE);
            tx_idle().then_some(())
        })
        .await
    }
}

/// Receiving half of [`Uart1`].
pub struct Uart1Rx {
    full_threshold: usize,
    /// Bytes stayed in the FIFO after the last read: return them at once,
    /// since the idle interrupt may not fire again for them.
    leftover: bool,
}

impl Uart1Rx {
    /// Moves the received bytes into `buf`.
    fn drain(&mut self, buf: &mut [u8]) -> usize {
        // Clear first: bytes arriving during the copy raise the flags again
        // or are caught by `leftover`.
        clear_interrupts(INT_RX_FULL | INT_RX_IDLE);
        let n = rx_count().min(buf.len());
        for byte in &mut buf[..n] {
            *byte = regs().fifo().read().rxfifo_rd_byte().bits();
        }
        self.leftover = rx_count() > 0;
        n
    }

    async fn read_inner(&mut self, buf: &mut [u8], irq: bool) -> Result<usize, Error> {
        if buf.is_empty() {
            return Ok(0);
        }
        wait(Side::Rx, INT_RX_ALL, irq, || {
            if let Some(error) = take_rx_error() {
                return Some(Err(error));
            }
            let count = rx_count();
            if count == 0 {
                self.leftover = false;
                clear_interrupts(INT_RX_FULL | INT_RX_IDLE);
                return None;
            }
            let flags = regs().int_raw().read().bits() & (INT_RX_FULL | INT_RX_IDLE);
            let enough = count >= buf.len() || count >= self.full_threshold;
            (self.leftover || enough || flags != 0).then(|| Ok(self.drain(buf)))
        })
        .await
    }

    /// Like the async `read`, but fails with [`Error::Timeout`] if nothing
    /// completes the read within `timeout_ms` milliseconds. Bytes already
    /// received stay in the FIFO.
    pub async fn read_with_timeout<D: DelayNs>(
        &mut self,
        buf: &mut [u8],
        delay: &mut D,
        timeout_ms: u32,
    ) -> Result<usize, Error> {
        let mut read = pin!(self.read_inner(buf, true));
        let mut timer = pin!(delay.delay_ms(timeout_ms));
        poll_fn(|cx| {
            if let Poll::Ready(result) = read.as_mut().poll(cx) {
                return Poll::Ready(result);
            }
            if timer.as_mut().poll(cx).is_ready() {
                return Poll::Ready(Err(Error::Timeout));
            }
            Poll::Pending
        })
        .await
    }
}

/// `UART1`, both halves.
pub struct Uart1 {
    tx: Uart1Tx,
    rx: Uart1Rx,
}

impl Uart1 {
    /// Configures `UART1` on two GPIOs (`tx` first, then `rx`).
    ///
    /// # Errors
    ///
    /// [`Error::InvalidArgument`] for a pin out of range, identical pins, a
    /// baud rate that cannot be produced or a threshold out of range.
    pub fn new(tx: u8, rx: u8, config: Config) -> Result<Self, Error> {
        if tx > MAX_PIN || rx > MAX_PIN || tx == rx {
            return Err(Error::InvalidArgument);
        }
        if !(1..FIFO_LEN as u8).contains(&config.rx_full_threshold)
            || !(1..=MAX_IDLE_CHARS).contains(&config.rx_idle_timeout)
        {
            return Err(Error::InvalidArgument);
        }
        let divider = baud::divider(baud::XTAL_HZ, config.baud).ok_or(Error::InvalidArgument)?;

        Self::hw_init(config, divider);
        Self::route_pins(tx, rx);
        // Drop whatever the line produced while it was being connected.
        reset_rx_fifo();
        clear_interrupts(u32::MAX);

        #[cfg(feature = "uart-irq")]
        irq::bind();

        Ok(Self {
            tx: Uart1Tx { _private: () },
            rx: Uart1Rx {
                full_threshold: config.rx_full_threshold as usize,
                leftover: false,
            },
        })
    }

    /// Splits into two halves that can be moved to different tasks.
    pub fn split(self) -> (Uart1Tx, Uart1Rx) {
        (self.tx, self.rx)
    }

    /// Borrows both halves.
    pub fn split_mut(&mut self) -> (&mut Uart1Tx, &mut Uart1Rx) {
        (&mut self.tx, &mut self.rx)
    }

    fn hw_init(config: Config, divider: baud::Divider) {
        let system = unsafe { pac::SYSTEM::steal() };
        // The FIFO memory is shared with UART0: enable it, never reset it.
        system.perip_clk_en0().modify(|_, w| {
            w.uart_mem_clk_en().set_bit();
            w.uart1_clk_en().set_bit()
        });
        system.perip_rst_en0().modify(|_, w| w.uart1_rst().set_bit());
        system.perip_rst_en0().modify(|_, w| w.uart1_rst().clear_bit());

        let uart = regs();
        uart.clk_conf().modify(|_, w| w.rst_core().set_bit());
        uart.clk_conf().modify(|_, w| unsafe {
            w.sclk_sel().bits(3); // XTAL, 40 MHz
            w.sclk_div_num().bits(divider.sclk_div_num);
            w.sclk_div_a().bits(0);
            w.sclk_div_b().bits(0);
            w.sclk_en().set_bit();
            w.tx_sclk_en().set_bit();
            w.rx_sclk_en().set_bit();
            w.rst_core().clear_bit()
        });
        uart.int_ena().write(|w| unsafe { w.bits(0) });
        uart.clkdiv().write(|w| unsafe {
            w.clkdiv().bits(divider.integer);
            w.frag().bits(divider.fraction)
        });
        uart.conf0().modify(|_, w| unsafe {
            w.bit_num().bits(config.data_bits as u8);
            w.parity_en().bit(config.parity != Parity::None);
            w.parity().bit(config.parity == Parity::Odd);
            w.stop_bit_num().bits(config.stop_bits as u8 + 1);
            w.err_wr_mask().set_bit()
        });
        uart.conf1().modify(|_, w| unsafe {
            w.rxfifo_full_thrhd().bits(config.rx_full_threshold as u16);
            w.txfifo_empty_thrhd().bits(TX_EMPTY_THRESHOLD);
            w.rx_tout_en().set_bit()
        });
        let idle_bits = config.rx_idle_timeout as u16 * config.char_bits();
        uart.mem_conf()
            .modify(|_, w| unsafe { w.rx_tout_thrhd().bits(idle_bits) });
        uart.idle_conf().modify(|_, w| unsafe { w.tx_idle_num().bits(0) });
        sync_regs();
    }

    fn route_pins(tx: u8, rx: u8) {
        let io_mux = unsafe { pac::IO_MUX::steal() };
        let gpio = unsafe { pac::GPIO::steal() };

        io_mux.gpio(tx as usize).modify(|_, w| unsafe { w.mcu_sel().bits(1) });
        gpio.func_out_sel_cfg(tx as usize).write(|w| unsafe {
            w.out_sel().bits(SIG_U1);
            w.oen_sel().clear_bit()
        });

        // Pull-up: a floating RX line would otherwise read as breaks.
        io_mux.gpio(rx as usize).modify(|_, w| unsafe {
            w.fun_ie().set_bit();
            w.fun_wpu().set_bit();
            w.fun_wpd().clear_bit();
            w.mcu_sel().bits(1)
        });
        gpio.enable_w1tc().write(|w| unsafe { w.bits(1 << rx) });
        gpio.func_in_sel_cfg(SIG_U1 as usize).write(|w| unsafe {
            w.in_sel().bits(rx);
            w.sel().set_bit()
        });
    }
}

// --- Trait implementations -------------------------------------------------

impl embedded_io::ErrorType for Uart1Tx {
    type Error = Error;
}
impl embedded_io::ErrorType for Uart1Rx {
    type Error = Error;
}
impl embedded_io::ErrorType for Uart1 {
    type Error = Error;
}
impl nb_serial::ErrorType for Uart1Tx {
    type Error = Error;
}
impl nb_serial::ErrorType for Uart1Rx {
    type Error = Error;
}
impl nb_serial::ErrorType for Uart1 {
    type Error = Error;
}

impl embedded_io::Write for Uart1Tx {
    fn write(&mut self, buf: &[u8]) -> Result<usize, Error> {
        Ok(block_on(self.write_inner(buf, false)))
    }

    fn flush(&mut self) -> Result<(), Error> {
        block_on(self.flush_inner(false));
        Ok(())
    }
}

impl embedded_io::WriteReady for Uart1Tx {
    fn write_ready(&mut self) -> Result<bool, Error> {
        Ok(tx_space() > 0)
    }
}

impl embedded_io::Read for Uart1Rx {
    fn read(&mut self, buf: &mut [u8]) -> Result<usize, Error> {
        block_on(self.read_inner(buf, false))
    }
}

impl embedded_io::ReadReady for Uart1Rx {
    fn read_ready(&mut self) -> Result<bool, Error> {
        Ok(rx_count() > 0 || regs().int_raw().read().bits() & INT_RX_ERRORS != 0)
    }
}

impl embedded_io_async::Write for Uart1Tx {
    async fn write(&mut self, buf: &[u8]) -> Result<usize, Error> {
        Ok(self.write_inner(buf, true).await)
    }

    async fn flush(&mut self) -> Result<(), Error> {
        self.flush_inner(true).await;
        Ok(())
    }
}

impl embedded_io_async::Read for Uart1Rx {
    async fn read(&mut self, buf: &mut [u8]) -> Result<usize, Error> {
        self.read_inner(buf, true).await
    }
}

impl nb_serial::Write<u8> for Uart1Tx {
    fn write(&mut self, word: u8) -> nb::Result<(), Error> {
        match fill_tx(&[word]) {
            0 => Err(nb::Error::WouldBlock),
            _ => Ok(()),
        }
    }

    fn flush(&mut self) -> nb::Result<(), Error> {
        if tx_idle() { Ok(()) } else { Err(nb::Error::WouldBlock) }
    }
}

impl nb_serial::Read<u8> for Uart1Rx {
    fn read(&mut self) -> nb::Result<u8, Error> {
        if let Some(error) = take_rx_error() {
            return Err(nb::Error::Other(error));
        }
        let mut byte = [0];
        match self.drain(&mut byte) {
            0 => Err(nb::Error::WouldBlock),
            _ => Ok(byte[0]),
        }
    }
}

impl embedded_io::Write for Uart1 {
    fn write(&mut self, buf: &[u8]) -> Result<usize, Error> {
        embedded_io::Write::write(&mut self.tx, buf)
    }

    fn flush(&mut self) -> Result<(), Error> {
        embedded_io::Write::flush(&mut self.tx)
    }
}

impl embedded_io::Read for Uart1 {
    fn read(&mut self, buf: &mut [u8]) -> Result<usize, Error> {
        embedded_io::Read::read(&mut self.rx, buf)
    }
}

impl embedded_io_async::Write for Uart1 {
    async fn write(&mut self, buf: &[u8]) -> Result<usize, Error> {
        embedded_io_async::Write::write(&mut self.tx, buf).await
    }

    async fn flush(&mut self) -> Result<(), Error> {
        embedded_io_async::Write::flush(&mut self.tx).await
    }
}

impl embedded_io_async::Read for Uart1 {
    async fn read(&mut self, buf: &mut [u8]) -> Result<usize, Error> {
        embedded_io_async::Read::read(&mut self.rx, buf).await
    }
}

impl nb_serial::Write<u8> for Uart1 {
    fn write(&mut self, word: u8) -> nb::Result<(), Error> {
        nb_serial::Write::write(&mut self.tx, word)
    }

    fn flush(&mut self) -> nb::Result<(), Error> {
        nb_serial::Write::flush(&mut self.tx)
    }
}

impl nb_serial::Read<u8> for Uart1 {
    fn read(&mut self) -> nb::Result<u8, Error> {
        nb_serial::Read::read(&mut self.rx)
    }
}

/// Interrupt-driven waits (feature `uart-irq`). The handler only masks the
/// sources that fired and wakes the matching task; it never touches the FIFOs.
#[cfg(feature = "uart-irq")]
mod irq {
    use core::cell::RefCell;
    use core::task::Waker;

    use critical_section::Mutex;

    use super::{INT_RX_ALL, INT_TX_ALL, Side, regs};
    use crate::interrupt::{self, Interrupt, Priority};

    static WAKERS: Mutex<RefCell<[Option<Waker>; 2]>> = Mutex::new(RefCell::new([None, None]));

    pub(super) fn bind() {
        interrupt::bind(Interrupt::UART1, uart1_interrupt_handler, Priority::P1);
    }

    /// `INT_ENA` is shared by both halves and the handler: only modify it
    /// inside a critical section.
    pub(super) fn arm(side: Side, bits: u32, waker: &Waker) {
        critical_section::with(|cs| {
            WAKERS.borrow_ref_mut(cs)[side as usize] = Some(waker.clone());
            regs().int_ena().modify(|r, w| unsafe { w.bits(r.bits() | bits) });
        });
    }

    pub(super) fn disarm(side: Side) {
        let bits = match side {
            Side::Tx => INT_TX_ALL,
            Side::Rx => INT_RX_ALL,
        };
        critical_section::with(|cs| {
            regs().int_ena().modify(|r, w| unsafe { w.bits(r.bits() & !bits) });
            WAKERS.borrow_ref_mut(cs)[side as usize] = None;
        });
    }

    extern "C" fn uart1_interrupt_handler() {
        critical_section::with(|cs| {
            let fired = regs().int_st().read().bits();
            // Flags stay set in INT_RAW for the task to read.
            regs().int_ena().modify(|r, w| unsafe { w.bits(r.bits() & !fired) });
            let mut wakers = WAKERS.borrow_ref_mut(cs);
            for (side, mask) in [(Side::Tx, INT_TX_ALL), (Side::Rx, INT_RX_ALL)] {
                if fired & mask != 0
                    && let Some(waker) = wakers[side as usize].take()
                {
                    waker.wake();
                }
            }
        });
    }
}
