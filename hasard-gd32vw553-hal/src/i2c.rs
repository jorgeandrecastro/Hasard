//! Blocking I2C master driver for the GD32VW553 `I2C0`/`I2C1`, with
//! interrupt-driven async transfers behind the `i2c-irq` feature
//! (without it, async transfers fall back to the blocking polling
//! transfers, like the CH32 HAL).
//!
//! The peripheral is an STM32F7-style I2C (TIMING register, reload/AUTOEND
//! byte-count modes). Transfers use AUTOEND with `BYTENUM` (chunks of at
//! most 255 bytes), polling `TI`/`RBNE`/`STPDET` like the SPL polling
//! examples, with NACK detection and a poll timeout. Pin routing (e.g.
//! I2C0: PA2=SCL, PA3=SDA, AF4, open-drain) and the I2C clock enable in RCU
//! are the caller's job; see `Pin::into_alternate_function_open_drain`.
//!
//! Timing (`PSC`/`SCLL`/`SCLH`/`SCLDELY`/`SDADELY`) is approximated from the
//! input clock and target frequency (equal low/high periods, prescaler
//! chosen to fit the 8-bit fields, `SCLDELY`/`SDADELY` following the SPL
//! EEPROM example values). Full timing-register analysis against the user
//! manual is still pending.

use core::fmt;
use core::ops::Deref;

#[cfg(feature = "i2c-irq")]
use core::future::poll_fn;
#[cfg(feature = "i2c-irq")]
use core::task::{Poll, Waker};

use embedded_hal::i2c::{ErrorKind, ErrorType, NoAcknowledgeSource, Operation};

use crate::pac;

// STAT bit positions (GD32VW55x SPL gd32vw55x_i2c.h).
const STAT_TI: u32 = 1 << 1;
const STAT_RBNE: u32 = 1 << 2;
const STAT_ADDSEND: u32 = 1 << 3;
const STAT_NACK: u32 = 1 << 4;
const STAT_STPDET: u32 = 1 << 5;
const STAT_TC: u32 = 1 << 6;
const STAT_BERR: u32 = 1 << 8;
const STAT_LOSTARB: u32 = 1 << 9;
const STAT_I2CBSY: u32 = 1 << 15;
// STATC clear bits share the STAT positions.
const STATC_ALL_ERRORS: u32 =
    STAT_NACK | STAT_STPDET | STAT_BERR | STAT_LOSTARB | (1 << 10) | (1 << 11) | (1 << 12) | (1 << 13);

// CTL1 bit positions.
const CTL1_TRDIR: u32 = 1 << 10;
const CTL1_START: u32 = 1 << 13;
const CTL1_NACKEN: u32 = 1 << 15;
const CTL1_AUTOEND: u32 = 1 << 25;

/// I2C bus error.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    /// Bus stayed busy past the timeout.
    Busy,
    /// A poll timed out.
    Timeout,
    /// Slave NACKed the address or a data byte.
    Nack,
    /// Arbitration lost.
    ArbitrationLost,
    /// Bus error flag set.
    BusError,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Error::Busy => "i2c bus busy",
            Error::Timeout => "i2c timeout",
            Error::Nack => "i2c nack",
            Error::ArbitrationLost => "i2c arbitration lost",
            Error::BusError => "i2c bus error",
        };
        f.write_str(s)
    }
}

impl embedded_hal::i2c::Error for Error {
    fn kind(&self) -> ErrorKind {
        match self {
            Error::Nack => ErrorKind::NoAcknowledge(NoAcknowledgeSource::Unknown),
            Error::ArbitrationLost => ErrorKind::ArbitrationLoss,
            Error::BusError | Error::Busy | Error::Timeout => ErrorKind::Other,
        }
    }
}

/// I2C configuration.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Config {
    /// SCL frequency in Hz (default 100_000).
    pub frequency_hz: u32,
    /// Frequency of the clock feeding the I2C peripheral (APB clock), in Hz.
    pub input_clock_hz: u32,
    /// Status poll budget per wait.
    pub timeout_polls: u32,
}

impl Config {
    /// Configuration for an `input_clock_hz` peripheral clock, 100 kHz SCL.
    pub const fn new(input_clock_hz: u32) -> Self {
        Self {
            frequency_hz: 100_000,
            input_clock_hz,
            timeout_polls: 200_000,
        }
    }
}

/// Blocking I2C master over an `I2C0`/`I2C1` peripheral.
pub struct I2c<R> {
    regs: R,
    config: Config,
}

/// `I2C0`, APB1.
pub type I2c0 = I2c<pac::I2c0>;
/// `I2C1`, APB1.
pub type I2c1 = I2c<pac::I2c1>;

/// An I2C instance register block with known event/error vectors.
pub trait Instance: Deref<Target = pac::i2c0::RegisterBlock> {
    /// Event interrupt vector (TI/RBNE/NACK/STPDET/TC sources).
    const EV: crate::pac::interrupt::ExternalInterrupt;
    /// Error interrupt vector.
    const ER: crate::pac::interrupt::ExternalInterrupt;
    /// EV/ER handler for this instance (masks sources, then wakes).
    #[cfg(feature = "i2c-irq")]
    const HANDLER: crate::interrupt::Handler;
}

impl Instance for pac::I2c0 {
    const EV: crate::pac::interrupt::ExternalInterrupt = crate::pac::interrupt::ExternalInterrupt::I2C0_EV;
    const ER: crate::pac::interrupt::ExternalInterrupt = crate::pac::interrupt::ExternalInterrupt::I2C0_ER;
    #[cfg(feature = "i2c-irq")]
    const HANDLER: crate::interrupt::Handler = i2c0_ev_wake;
}

impl Instance for pac::I2c1 {
    const EV: crate::pac::interrupt::ExternalInterrupt = crate::pac::interrupt::ExternalInterrupt::I2C1_EV;
    const ER: crate::pac::interrupt::ExternalInterrupt = crate::pac::interrupt::ExternalInterrupt::I2C1_ER;
    #[cfg(feature = "i2c-irq")]
    const HANDLER: crate::interrupt::Handler = i2c1_ev_wake;
}

fn timing(input_clock_hz: u32, frequency_hz: u32) -> (u8, u8, u8, u8, u8) {
    // Half period in input-clock cycles, split equally between SCLL/SCLH.
    let half = (input_clock_hz / (2 * frequency_hz.max(1))).max(2);
    let mut psc: u32 = 0;
    while psc < 15 && half / (psc + 1) > 256 {
        psc += 1;
    }
    let v = (half / (psc + 1)).saturating_sub(1).min(255);
    let scldely = 8u32.min(v.max(1));
    (psc as u8, v as u8, v as u8, scldely as u8, 0)
}

impl<R> I2c<R>
where
    R: Instance,
{
    /// Creates and enables the I2C master at the configured frequency.
    pub fn new(regs: R, config: Config) -> Self {
        let i2c = Self { regs, config };
        i2c.regs.ctl0().modify(|_r, w| w.i2cen().clear_bit());

        let (psc, scll, sclh, scldely, sdadely) = timing(config.input_clock_hz, config.frequency_hz);
        i2c.regs.timing().write(|w| unsafe {
            w.psc().bits(psc);
            w.scldely().bits(scldely);
            w.sdadely().bits(sdadely);
            w.sclh().bits(sclh);
            w.scll().bits(scll)
        });

        i2c.regs.ctl0().modify(|_r, w| unsafe {
            w.dnf().bits(0);
            w.i2cen().set_bit()
        });

        #[cfg(feature = "i2c-irq")]
        {
            // One parked transfer at a time (single static waker slot);
            // both vectors wake it, the state machine re-reads STAT.
            // Peripheral sources start masked and are armed by `park`
            // at each wait (the handler masks them again before waking,
            // so a level source cannot re-trap in a storm).
            crate::interrupt::bind(R::EV, R::HANDLER, crate::interrupt::Priority::DEFAULT);
            crate::interrupt::bind(R::ER, R::HANDLER, crate::interrupt::Priority::DEFAULT);
        }
        i2c
    }

    fn stat(&self) -> u32 {
        self.regs.stat().read().bits()
    }

    fn clear_flags(&self, bits: u32) {
        self.regs.statc().write(|w| unsafe { w.bits(bits) });
    }

    fn poll(&self, mask: u32) -> Result<(), Error> {
        let mut timeout = self.config.timeout_polls;
        loop {
            let st = self.stat();
            if st & mask != 0 {
                return Ok(());
            }
            if st & STAT_NACK != 0 {
                return Err(Error::Nack);
            }
            if st & STAT_LOSTARB != 0 {
                return Err(Error::ArbitrationLost);
            }
            if st & STAT_BERR != 0 {
                return Err(Error::BusError);
            }
            timeout -= 1;
            if timeout == 0 {
                return Err(Error::Timeout);
            }
        }
    }

    fn fail_stop(&self, err: Error) -> Error {
        // Best-effort STOP, then clear sticky flags for the next transfer.
        self.regs.ctl1().modify(|_r, w| w.stop().set_bit());
        let _ = self.poll(STAT_STPDET);
        self.clear_flags(STATC_ALL_ERRORS | (1 << 3));
        err
    }

    fn wait_address_done(&self) -> Result<(), Error> {
        // STM32F7-style flow: ADDSEND after the address ACK, cleared via
        // STATC. The SPL polling example instead waits for TI directly;
        // accept either to cover both semantics (NACK checked in poll).
        let mut timeout = self.config.timeout_polls;
        loop {
            let st = self.stat();
            if st & STAT_NACK != 0 {
                self.clear_flags(STAT_NACK);
                return Err(Error::Nack);
            }
            if st & STAT_ADDSEND != 0 {
                self.clear_flags(STAT_ADDSEND);
                return Ok(());
            }
            if st & STAT_TI != 0 {
                return Ok(());
            }
            timeout -= 1;
            if timeout == 0 {
                return Err(Error::Timeout);
            }
        }
    }

    fn start(&self, address: u8, read: bool, bytenum: u8, autoend: bool) {
        let mut ctl1 = u32::from((address as u32) << 1);
        if read {
            ctl1 |= CTL1_TRDIR;
        }
        ctl1 |= CTL1_NACKEN;
        ctl1 |= u32::from(bytenum) << 16;
        if autoend {
            ctl1 |= CTL1_AUTOEND;
        }
        ctl1 |= CTL1_START;
        self.regs.ctl1().write(|w| unsafe { w.bits(ctl1) });
    }

    fn write_chunk(&self, address: u8, data: &[u8], autoend: bool, wait_bus: bool) -> Result<(), Error> {
        if wait_bus {
            self.poll_bus_free()?;
        }
        self.start(address, false, data.len() as u8, autoend);
        self.wait_address_done().map_err(|e| self.fail_stop(e))?;
        for &byte in data {
            self.poll(STAT_TI).map_err(|e| self.fail_stop(e))?;
            self.regs.tdata().write(|w| unsafe { w.tdata().bits(byte) });
        }
        if autoend {
            self.poll(STAT_STPDET).map_err(|e| self.fail_stop(e))?;
            self.clear_flags(STAT_STPDET | STAT_NACK);
        } else {
            self.poll(STAT_TC).map_err(|e| self.fail_stop(e))?;
        }
        Ok(())
    }

    fn read_chunk(&self, address: u8, buffer: &mut [u8], autoend: bool, wait_bus: bool) -> Result<(), Error> {
        if wait_bus {
            self.poll_bus_free()?;
        }
        self.start(address, true, buffer.len() as u8, autoend);
        self.wait_address_done().map_err(|e| self.fail_stop(e))?;
        for slot in buffer.iter_mut() {
            self.poll(STAT_RBNE).map_err(|e| self.fail_stop(e))?;
            *slot = self.regs.rdata().read().rdata().bits();
        }
        if autoend {
            self.poll(STAT_STPDET).map_err(|e| self.fail_stop(e))?;
            self.clear_flags(STAT_STPDET | STAT_NACK);
        } else {
            self.poll(STAT_TC).map_err(|e| self.fail_stop(e))?;
        }
        Ok(())
    }

    fn poll_bus_free(&self) -> Result<(), Error> {
        let mut timeout = self.config.timeout_polls;
        while self.stat() & STAT_I2CBSY != 0 {
            timeout -= 1;
            if timeout == 0 {
                return Err(Error::Busy);
            }
        }
        Ok(())
    }

    fn write_all(&self, address: u8, data: &[u8]) -> Result<(), Error> {
        if data.is_empty() {
            // Address probe: BYTENUM=0 + AUTOEND generates address + STOP.
            return self.write_chunk(address, data, true, true);
        }
        for chunk in data.chunks(255) {
            self.write_chunk(address, chunk, true, true)?;
        }
        Ok(())
    }

    fn read_all(&self, address: u8, buffer: &mut [u8]) -> Result<(), Error> {
        // Chunks of 255 in separate transactions (STOP between chunks);
        // streaming slaves that expect a continuous read must stay below
        // 255 bytes per call or use `write_read`.
        for chunk in buffer.chunks_mut(255) {
            self.read_chunk(address, chunk, true, true)?;
        }
        Ok(())
    }

    /// Blocking transaction dispatch shared by the `embedded-hal` and
    /// `embedded-hal-async` trait implementations.
    pub(crate) fn transaction_blocking(&self, address: u8, operations: &mut [Operation<'_>]) -> Result<(), Error> {
        match operations {
            [] => Ok(()),
            [Operation::Write(w)] => self.write_all(address, w),
            [Operation::Read(r)] => self.read_all(address, r),
            [Operation::Write(w), Operation::Read(r)] => self.write_read_all(address, w, r),
            // Longer op lists: sequential transactions with STOP between
            // operations (no repeated START chaining beyond write+read).
            _ => {
                for op in operations.iter_mut() {
                    match op {
                        Operation::Write(w) => self.write_all(address, w)?,
                        Operation::Read(r) => self.read_all(address, r)?,
                    }
                }
                Ok(())
            }
        }
    }

    fn write_read_all(&self, address: u8, write: &[u8], read: &mut [u8]) -> Result<(), Error> {
        if write.is_empty() {
            return self.read_all(address, read);
        }
        if read.is_empty() {
            return self.write_all(address, write);
        }
        // Single-byte-count phase (<= 255 each), repeated START between.
        self.write_chunk(address, write, false, true)?;
        self.read_chunk(address, read, true, false)
    }
}

/// Waker parked by the in-flight async transfer (single slot: one
/// transfer at a time, like the BL61x I2C IRQ driver).
#[cfg(feature = "i2c-irq")]
static EV_WAKER: critical_section::Mutex<core::cell::RefCell<Option<Waker>>> =
    critical_section::Mutex::new(core::cell::RefCell::new(None));

/// Masks all I2C interrupt sources (handler side, before waking, so a
/// level source cannot re-trap in a storm while the task is parked out;
/// `park` re-arms them at the next wait).
#[cfg(feature = "i2c-irq")]
fn mask_i2c_ints(regs: &pac::i2c0::RegisterBlock) {
    regs.ctl0().modify(|_r, w| {
        w.tie().clear_bit();
        w.rbneie().clear_bit();
        w.nackie().clear_bit();
        w.stpdetie().clear_bit();
        w.errie().clear_bit()
    });
}

#[cfg(feature = "i2c-irq")]
fn wake_parked() {
    let waker = critical_section::with(|cs| EV_WAKER.borrow(cs).borrow_mut().take());
    if let Some(waker) = waker {
        waker.wake();
    }
}

/// I2C0 event/error handler: mask sources, then wake the parked
/// transfer; the state machine re-reads STAT and clears flags.
#[cfg(feature = "i2c-irq")]
extern "C" fn i2c0_ev_wake() {
    // SAFETY: fixed-address MMIO peripheral; steal() only builds the handle.
    let regs = unsafe { pac::I2c0::steal() };
    mask_i2c_ints(&regs);
    wake_parked();
}

/// I2C1 event/error handler (see `i2c0_ev_wake`).
#[cfg(feature = "i2c-irq")]
extern "C" fn i2c1_ev_wake() {
    // SAFETY: fixed-address MMIO peripheral; steal() only builds the handle.
    let regs = unsafe { pac::I2c1::steal() };
    mask_i2c_ints(&regs);
    wake_parked();
}

#[cfg(feature = "i2c-irq")]
impl<R> I2c<R>
where
    R: Instance,
{
    fn park(&self, waker: &Waker) {
        // (Re-)arm the peripheral sources the handler masked, then park.
        // The caller checks STAT right after parking, so a flag that
        // arrived while masked is seen without needing a new interrupt.
        self.regs.ctl0().modify(|_r, w| {
            w.tie().set_bit();
            w.rbneie().set_bit();
            w.nackie().set_bit();
            w.stpdetie().set_bit();
            w.errie().set_bit()
        });
        critical_section::with(|cs| {
            *EV_WAKER.borrow(cs).borrow_mut() = Some(waker.clone());
        });
    }

    async fn wait_bits_async(&self, mask: u32) -> Result<(), Error> {
        poll_fn(|cx| {
            self.park(cx.waker());
            let st = self.stat();
            if st & STAT_NACK != 0 {
                Poll::Ready(Err(Error::Nack))
            } else if st & STAT_LOSTARB != 0 {
                Poll::Ready(Err(Error::ArbitrationLost))
            } else if st & STAT_BERR != 0 {
                Poll::Ready(Err(Error::BusError))
            } else if st & mask != 0 {
                Poll::Ready(Ok(()))
            } else {
                Poll::Pending
            }
        })
        .await
    }

    async fn wait_bus_free_async(&self) -> Result<(), Error> {
        poll_fn(|cx| {
            self.park(cx.waker());
            if self.stat() & STAT_I2CBSY == 0 {
                Poll::Ready(Ok(()))
            } else {
                Poll::Pending
            }
        })
        .await
    }

    async fn wait_address_done_async(&self) -> Result<(), Error> {
        poll_fn(|cx| {
            self.park(cx.waker());
            let st = self.stat();
            if st & STAT_NACK != 0 {
                self.clear_flags(STAT_NACK);
                Poll::Ready(Err(Error::Nack))
            } else if st & STAT_ADDSEND != 0 {
                self.clear_flags(STAT_ADDSEND);
                Poll::Ready(Ok(()))
            } else if st & STAT_TI != 0 {
                Poll::Ready(Ok(()))
            } else {
                Poll::Pending
            }
        })
        .await
    }

    async fn fail_stop_async(&self, err: Error) -> Error {
        self.regs.ctl1().modify(|_r, w| w.stop().set_bit());
        let _ = self.wait_bits_async(STAT_STPDET).await;
        self.clear_flags(STATC_ALL_ERRORS | (1 << 3));
        err
    }

    async fn write_chunk_async(&self, address: u8, data: &[u8], autoend: bool, wait_bus: bool) -> Result<(), Error> {
        if wait_bus {
            self.wait_bus_free_async().await?;
        }
        self.start(address, false, data.len() as u8, autoend);
        if let Err(e) = self.wait_address_done_async().await {
            return Err(self.fail_stop_async(e).await);
        }
        for &byte in data {
            if let Err(e) = self.wait_bits_async(STAT_TI).await {
                return Err(self.fail_stop_async(e).await);
            }
            self.regs.tdata().write(|w| unsafe { w.tdata().bits(byte) });
        }
        if autoend {
            if let Err(e) = self.wait_bits_async(STAT_STPDET).await {
                return Err(self.fail_stop_async(e).await);
            }
            self.clear_flags(STAT_STPDET | STAT_NACK);
        } else {
            if let Err(e) = self.wait_bits_async(STAT_TC).await {
                return Err(self.fail_stop_async(e).await);
            }
        }
        Ok(())
    }

    async fn read_chunk_async(
        &self,
        address: u8,
        buffer: &mut [u8],
        autoend: bool,
        wait_bus: bool,
    ) -> Result<(), Error> {
        if wait_bus {
            self.wait_bus_free_async().await?;
        }
        self.start(address, true, buffer.len() as u8, autoend);
        if let Err(e) = self.wait_address_done_async().await {
            return Err(self.fail_stop_async(e).await);
        }
        for slot in buffer.iter_mut() {
            if let Err(e) = self.wait_bits_async(STAT_RBNE).await {
                return Err(self.fail_stop_async(e).await);
            }
            *slot = self.regs.rdata().read().rdata().bits();
        }
        if autoend {
            if let Err(e) = self.wait_bits_async(STAT_STPDET).await {
                return Err(self.fail_stop_async(e).await);
            }
            self.clear_flags(STAT_STPDET | STAT_NACK);
        } else {
            if let Err(e) = self.wait_bits_async(STAT_TC).await {
                return Err(self.fail_stop_async(e).await);
            }
        }
        Ok(())
    }

    async fn write_all_async(&self, address: u8, data: &[u8]) -> Result<(), Error> {
        if data.is_empty() {
            return self.write_chunk_async(address, data, true, true).await;
        }
        for chunk in data.chunks(255) {
            self.write_chunk_async(address, chunk, true, true).await?;
        }
        Ok(())
    }

    async fn read_all_async(&self, address: u8, buffer: &mut [u8]) -> Result<(), Error> {
        for chunk in buffer.chunks_mut(255) {
            self.read_chunk_async(address, chunk, true, true).await?;
        }
        Ok(())
    }

    async fn write_read_all_async(&self, address: u8, write: &[u8], read: &mut [u8]) -> Result<(), Error> {
        if write.is_empty() {
            return self.read_all_async(address, read).await;
        }
        if read.is_empty() {
            return self.write_all_async(address, write).await;
        }
        self.write_chunk_async(address, write, false, true).await?;
        self.read_chunk_async(address, read, true, false).await
    }
}

impl<R> ErrorType for I2c<R>
where
    R: Instance,
{
    type Error = Error;
}

impl<R> embedded_hal::i2c::I2c for I2c<R>
where
    R: Instance,
{
    fn transaction(&mut self, address: u8, operations: &mut [Operation<'_>]) -> Result<(), Error> {
        self.transaction_blocking(address, operations)
    }
}

/// `embedded-hal-async` I2C without `i2c-irq`: cooperative polling —
/// the blocking transfer runs to completion inside the call, so the
/// future is ready on first poll (CH32 HAL fallback pattern).
#[cfg(not(feature = "i2c-irq"))]
impl<R> embedded_hal_async::i2c::I2c for I2c<R>
where
    R: Instance,
{
    async fn transaction(&mut self, address: u8, operations: &mut [Operation<'_>]) -> Result<(), Error> {
        self.transaction_blocking(address, operations)
    }
}

/// `embedded-hal-async` I2C with `i2c-irq`: segmented waits park on
/// the EV/ER interrupt waker instead of polling.
#[cfg(feature = "i2c-irq")]
impl<R> embedded_hal_async::i2c::I2c for I2c<R>
where
    R: Instance,
{
    async fn transaction(&mut self, address: u8, operations: &mut [Operation<'_>]) -> Result<(), Error> {
        match operations {
            [] => Ok(()),
            [Operation::Write(w)] => self.write_all_async(address, w).await,
            [Operation::Read(r)] => self.read_all_async(address, r).await,
            [Operation::Write(w), Operation::Read(r)] => self.write_read_all_async(address, w, r).await,
            _ => {
                for op in operations.iter_mut() {
                    match op {
                        Operation::Write(w) => self.write_all_async(address, w).await?,
                        Operation::Read(r) => self.read_all_async(address, r).await?,
                    }
                }
                Ok(())
            }
        }
    }
}
