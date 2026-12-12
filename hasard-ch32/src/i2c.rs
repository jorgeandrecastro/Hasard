//! I2C master driver for the CH32V203 (`I2C1` / `I2C2`).
//!
//! **Async-first**: all bus logic lives in one `async` state machine. Both
//! [`embedded_hal_async::i2c::I2c`] (non-blocking) and
//! [`embedded_hal::i2c::I2c`] (blocking, for synchronous drivers) are
//! implemented on top of it. The driver only uses `core::task::Waker`, so it
//! runs under any Hasard executor.
//!
//! # Features
//!
//! - `i2c-irq`: interrupt-driven waits on `I2Cx_EV` / `I2Cx_ER`. Without it
//!   the async implementation polls cooperatively (yields on every poll).
//!
//! # Example
//!
//! ```rust,ignore
//! use embedded_hal_async::i2c::I2c as _;
//! use hasard_ch32::gpio::{PB6, PB7};
//! use hasard_ch32::i2c::{Config, I2c};
//!
//! let mut i2c = I2c::new(PB6::new(), PB7::new(), Config::default())?;
//! let mut id = [0u8; 1];
//! i2c.write_read(0x68, &[0x75], &mut id).await?;
//! ```
//!
//! # NACK source
//!
//! [`Error::NoAcknowledge`] carries a [`NoAcknowledgeSource`]: `Address` if
//! the NACK arrives while the address byte is in flight, `Data` afterwards.
//!
//! # Error recovery and cancellation
//!
//! After any error the driver sends STOP (best effort), runs a bus clear
//! (up to 9 SCL pulses if a slave holds SDA low), resets the peripheral and
//! reconfigures it. The same recovery runs at the start of a transaction if
//! the previous future was dropped mid-flight.

use core::fmt;
use core::future::{Future, poll_fn};
use core::hint::spin_loop;
use core::marker::PhantomData;
use core::pin::pin;
use core::task::{Context, Poll, Waker};

use embedded_hal::i2c::{ErrorKind, ErrorType, I2c as BlockingI2c, NoAcknowledgeSource, Operation};
use embedded_hal_async::i2c::I2c as AsyncI2c;

use crate::cpu;
use crate::gpio::{Level, Mode, PB6, PB7, PB10, PB11, Pin, Speed};
use crate::pac::i2c::I2c as Regs;
use crate::pac::i2c::regs::Star1;
use crate::pac::{I2C1, I2C2};
use crate::time::Hertz;

const MIN_FREQ: u32 = 1_000;
const MAX_FREQ: u32 = 400_000;
const DEFAULT_TIMEOUT_POLLS: u32 = 200_000;
/// Spins allowed for the STOP bit to clear during error handling.
const STOP_SPINS: u32 = 10_000;

// ───────────────────────── Config ─────────────────────────

/// I2C configuration. Built with chained methods; `#[non_exhaustive]` so new
/// settings are never a breaking change.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub struct Config {
    /// SCL frequency in Hz (1 kHz ..= 400 kHz). Default: 100 kHz.
    pub frequency: u32,
    /// APB1 (PCLK1) frequency, 2..=36 MHz. Default: 8 MHz (HSI, no PLL).
    pub pclk1: Hertz,
    /// CPU clock, only used to time the bus-clear pulses. Default: 8 MHz.
    pub core_clock: Hertz,
}

impl Config {
    pub const fn new() -> Self {
        Self {
            frequency: 100_000,
            pclk1: Hertz::mhz(8),
            core_clock: Hertz::mhz(8),
        }
    }

    #[must_use]
    pub const fn frequency(mut self, hz: u32) -> Self {
        self.frequency = hz;
        self
    }

    #[must_use]
    pub const fn pclk1(mut self, hz: Hertz) -> Self {
        self.pclk1 = hz;
        self
    }

    #[must_use]
    pub const fn core_clock(mut self, hz: Hertz) -> Self {
        self.core_clock = hz;
        self
    }

    fn timing(&self) -> Timing {
        let pclk = self.pclk1.0;
        let f = self.frequency;
        let mhz = pclk / 1_000_000;
        if f <= 100_000 {
            Timing {
                fast: false,
                ccr: pclk / (2 * f),
                trise: mhz + 1,
                mhz,
            }
        } else {
            Timing {
                fast: true,
                ccr: pclk / (3 * f),
                trise: mhz * 300 / 1000 + 1,
                mhz,
            }
        }
    }

    fn validate(&self) -> Result<(), Error> {
        let mhz = self.pclk1.0 / 1_000_000;
        if !(2..=36).contains(&mhz) || !(MIN_FREQ..=MAX_FREQ).contains(&self.frequency) {
            return Err(Error::InvalidArgument);
        }
        let t = self.timing();
        let min_ccr = if t.fast { 1 } else { 4 };
        if t.ccr < min_ccr || t.ccr > 0xFFF {
            return Err(Error::InvalidArgument);
        }
        Ok(())
    }
}

impl Default for Config {
    fn default() -> Self {
        Self::new()
    }
}

struct Timing {
    fast: bool,
    ccr: u32,
    trise: u32,
    mhz: u32,
}

// ───────────────────────── Errors ─────────────────────────

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Error {
    Bus,
    Arbitration,
    Overrun,
    NoAcknowledge(NoAcknowledgeSource),
    Timeout,
    InvalidArgument,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Error::Bus => "bus error",
            Error::Arbitration => "arbitration lost",
            Error::Overrun => "overrun",
            Error::NoAcknowledge(NoAcknowledgeSource::Address) => "no acknowledge (address)",
            Error::NoAcknowledge(NoAcknowledgeSource::Data) => "no acknowledge (data)",
            Error::NoAcknowledge(_) => "no acknowledge",
            Error::Timeout => "timeout",
            Error::InvalidArgument => "invalid argument",
        };
        f.write_str(s)
    }
}

impl embedded_hal::i2c::Error for Error {
    fn kind(&self) -> ErrorKind {
        match self {
            Error::Bus => ErrorKind::Bus,
            Error::Arbitration => ErrorKind::ArbitrationLoss,
            Error::Overrun => ErrorKind::Overrun,
            Error::NoAcknowledge(src) => ErrorKind::NoAcknowledge(*src),
            Error::Timeout | Error::InvalidArgument => ErrorKind::Other,
        }
    }
}

fn decode_error(s: Star1, addr_phase: bool) -> Option<Error> {
    if s.berr() {
        Some(Error::Bus)
    } else if s.arlo() {
        Some(Error::Arbitration)
    } else if s.af() {
        Some(Error::NoAcknowledge(if addr_phase {
            NoAcknowledgeSource::Address
        } else {
            NoAcknowledgeSource::Data
        }))
    } else if s.ovr() {
        Some(Error::Overrun)
    } else {
        None
    }
}

// ───────────────────────── Instances & pins ─────────────────────────

mod sealed {
    pub trait Sealed {}
}

pub trait Instance: sealed::Sealed {
    const INDEX: usize;
    const EV_IRQ: u16;
    const ER_IRQ: u16;
    fn regs() -> Regs;
    fn enable_clock();
}

pub struct I2c1;
pub struct I2c2;
impl sealed::Sealed for I2c1 {}
impl sealed::Sealed for I2c2 {}

impl Instance for I2c1 {
    const INDEX: usize = 0;
    const EV_IRQ: u16 = 47;
    const ER_IRQ: u16 = 48;
    fn regs() -> Regs {
        I2C1
    }
    fn enable_clock() {
        crate::rcc::enable_i2c1()
    }
}
impl Instance for I2c2 {
    const INDEX: usize = 1;
    const EV_IRQ: u16 = 49;
    const ER_IRQ: u16 = 50;
    fn regs() -> Regs {
        I2C2
    }
    fn enable_clock() {
        crate::rcc::enable_i2c2()
    }
}

/// Pin operations needed by the driver (alternate function + bit-banged bus clear).
pub trait Line: sealed::Sealed {
    fn line_alternate(&mut self);
    fn line_open_drain(&mut self);
    fn line_drive(&mut self, high: bool);
    fn line_read(&mut self) -> bool;
}
pub trait SclPin<T: Instance>: Line {}
pub trait SdaPin<T: Instance>: Line {}

macro_rules! i2c_pin {
    ($pin:ty, $trait:ident, $inst:ty) => {
        impl sealed::Sealed for $pin {}
        impl Line for $pin {
            fn line_alternate(&mut self) {
                self.configure(Mode::AlternateOpenDrain(Speed::Mhz50));
            }
            fn line_open_drain(&mut self) {
                self.configure(Mode::OutputOpenDrain(Speed::Mhz2));
            }
            fn line_drive(&mut self, high: bool) {
                self.set_level(if high { Level::High } else { Level::Low });
            }
            fn line_read(&mut self) -> bool {
                Pin::is_high(self)
            }
        }
        impl $trait<$inst> for $pin {}
    };
}

i2c_pin!(PB6, SclPin, I2c1);
i2c_pin!(PB7, SdaPin, I2c1);
i2c_pin!(PB10, SclPin, I2c2);
i2c_pin!(PB11, SdaPin, I2c2);

// ───────────────────────── Helpers ─────────────────────────

#[inline]
fn op_info(op: &Operation<'_>) -> (bool, usize) {
    match op {
        Operation::Read(b) => (true, b.len()),
        Operation::Write(b) => (false, b.len()),
    }
}

/// Minimal executor used to run the shared state machine in blocking mode.
fn block_on<F: Future>(fut: F) -> F::Output {
    let mut fut = pin!(fut);
    let mut cx = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(v) = fut.as_mut().poll(&mut cx) {
            return v;
        }
        spin_loop();
    }
}

/// Which interrupt sources a wait needs.
#[derive(Clone, Copy)]
enum Wake {
    /// SB, ADDR, BTF (event interrupt only).
    Event,
    /// TXE, RXNE (event + buffer interrupts).
    Buffer,
}

/// Scatters received bytes over a run of adjacent `Read` operations.
struct Sink<'a, 'b> {
    ops: &'a mut [Operation<'b>],
    op: usize,
    pos: usize,
}

impl Sink<'_, '_> {
    fn put(&mut self, byte: u8) {
        while let Some(Operation::Read(buf)) = self.ops.get_mut(self.op) {
            if self.pos < buf.len() {
                buf[self.pos] = byte;
                self.pos += 1;
                return;
            }
            self.op += 1;
            self.pos = 0;
        }
    }
}

// ───────────────────────── Driver ─────────────────────────

pub struct I2c<T: Instance, SCL, SDA> {
    timeout_polls: u32,
    /// Use the interrupt-driven wait (async only, needs `i2c-irq`).
    irq: bool,
    /// Set while `run` executes; still set at the next call if the future was dropped.
    in_flight: bool,
    /// The address byte is in flight (distinguishes address / data NACK).
    addr_phase: bool,
    config: Config,
    scl: SCL,
    sda: SDA,
    _inst: PhantomData<T>,
}

impl<T: Instance, SCL: SclPin<T>, SDA: SdaPin<T>> I2c<T, SCL, SDA> {
    /// Creates and configures the I2C master. A stuck bus is cleared first.
    pub fn new(scl: SCL, sda: SDA, config: Config) -> Result<Self, Error> {
        config.validate()?;
        T::enable_clock();

        let mut this = Self {
            timeout_polls: DEFAULT_TIMEOUT_POLLS,
            irq: false,
            in_flight: false,
            addr_phase: false,
            config,
            scl,
            sda,
            _inst: PhantomData,
        };
        let _bus_free = this.hw_init();

        #[cfg(feature = "i2c-irq")]
        {
            irq::pfic_enable(T::EV_IRQ);
            irq::pfic_enable(T::ER_IRQ);
            cpu::interrupt_enable();
        }
        Ok(this)
    }

    /// Max polls per flag wait (blocking, or async without `i2c-irq`).
    #[must_use]
    pub fn with_timeout_polls(mut self, polls: u32) -> Self {
        self.timeout_polls = polls.max(1);
        self
    }

    /// Frees the bus and reinitialises the controller.
    /// Returns [`Error::Bus`] if SDA is still low afterwards.
    pub fn recover_bus(&mut self) -> Result<(), Error> {
        if self.recover() { Ok(()) } else { Err(Error::Bus) }
    }

    /// Disables the peripheral and gives the pins back.
    pub fn free(self) -> (SCL, SDA) {
        T::regs().ctlr1().modify(|v| v.set_pe(false));
        (self.scl, self.sda)
    }

    // ---- init / recovery ----

    /// Bit-banged bus clear. Leaves both pins as GPIO open-drain, driven high.
    /// Returns `true` if SDA is high at the end.
    fn bus_clear(&mut self) -> bool {
        // ~10 µs per half period, assuming ~3 cycles per `nop` iteration.
        let half = (self.config.core_clock.0 / 300_000).max(4);

        self.scl.line_drive(true);
        self.sda.line_drive(true);
        self.scl.line_open_drain();
        self.sda.line_open_drain();
        cpu::delay(half);

        if self.sda.line_read() {
            return true;
        }
        for _ in 0..9 {
            self.scl.line_drive(false);
            cpu::delay(half);
            self.scl.line_drive(true);
            cpu::delay(half);
            if self.sda.line_read() {
                break;
            }
        }
        // Manual STOP: SDA low -> SCL high -> SDA high.
        self.sda.line_drive(false);
        cpu::delay(half);
        self.scl.line_drive(true);
        cpu::delay(half);
        self.sda.line_drive(true);
        cpu::delay(half);
        self.sda.line_read()
    }

    /// Full (re)initialisation: bus clear, SWRST, timing, pins, PE.
    /// Follows the usual sequence: reset with the pins released as GPIO.
    fn hw_init(&mut self) -> bool {
        let r = T::regs();
        r.ctlr2().modify(|v| {
            v.set_itevten(false);
            v.set_iterren(false);
            v.set_itbufen(false);
        });
        r.ctlr1().modify(|v| v.set_pe(false));

        let bus_free = self.bus_clear();

        r.ctlr1().modify(|v| v.set_swrst(true));
        r.ctlr1().modify(|v| v.set_swrst(false));

        let t = self.config.timing();
        r.ctlr2().modify(|v| v.set_freq(t.mhz as u8));
        r.ckcfgr().write(|v| {
            v.set_f_s(t.fast);
            v.set_duty(false);
            v.set_ccr(t.ccr as u16);
        });
        r.rtr().write(|v| v.set_trise(t.trise as u8));

        self.scl.line_alternate();
        self.sda.line_alternate();
        r.ctlr1().modify(|v| v.set_pe(true));
        bus_free
    }

    fn recover(&mut self) -> bool {
        self.in_flight = false;
        self.addr_phase = false;
        self.hw_init()
    }

    /// Error path: best-effort STOP, then full recovery. Returns `e`.
    fn fail(&mut self, e: Error) -> Error {
        let r = T::regs();
        if e != Error::Arbitration {
            r.ctlr1().modify(|v| v.set_stop(true));
            for _ in 0..STOP_SPINS {
                if !r.ctlr1().read().stop() {
                    break;
                }
                spin_loop();
            }
        }
        self.recover();
        e
    }

    /// Clears flags and IRQ enables left by a previous transaction.
    fn reset_state(&mut self) {
        let r = T::regs();
        r.ctlr2().modify(|v| {
            v.set_itevten(false);
            v.set_iterren(false);
            v.set_itbufen(false);
        });
        r.star1().write(|_| {}); // rc_w0 flags
        r.ctlr1().modify(|v| {
            v.set_ack(true);
            v.set_pos(false);
        });
    }

    #[inline]
    fn clear_addr(r: &Regs) {
        let _ = r.star1().read();
        let _ = r.star2().read();
    }

    // ---- waiting ----

    async fn wait(&mut self, ev: Wake, cond: impl Fn(Star1) -> bool) -> Result<(), Error> {
        let addr_phase = self.addr_phase;

        #[cfg(feature = "i2c-irq")]
        let result = if self.irq {
            irq::wait::<T>(ev, addr_phase, cond).await
        } else {
            wait_poll::<T>(self.timeout_polls, addr_phase, cond).await
        };
        #[cfg(not(feature = "i2c-irq"))]
        let result = {
            let _ = ev;
            wait_poll::<T>(self.timeout_polls, addr_phase, cond).await
        };

        result.map_err(|e| self.fail(e))
    }

    /// BUSY has no interrupt: polled cooperatively in every mode.
    async fn wait_not_busy(&mut self) -> Result<(), Error> {
        let r = T::regs();
        let mut polls = self.timeout_polls;
        let result = poll_fn(|cx| {
            if !r.star2().read().busy() {
                return Poll::Ready(Ok(()));
            }
            if polls == 0 {
                return Poll::Ready(Err(Error::Timeout));
            }
            polls -= 1;
            cx.waker().wake_by_ref();
            Poll::Pending
        })
        .await;
        result.map_err(|e| self.fail(e))
    }

    // ---- state machine ----

    /// (Repeated) START + address byte, until ADDR is set.
    async fn start_address(&mut self, address: u8, read: bool) -> Result<(), Error> {
        let r = T::regs();
        self.addr_phase = true;
        r.ctlr1().modify(|v| {
            v.set_ack(read);
            v.set_pos(false);
            v.set_start(true);
        });
        self.wait(Wake::Event, |s| s.sb()).await?;
        r.datar().write(|v| v.set_datar((address << 1) | read as u8));
        self.wait(Wake::Event, |s| s.addr()).await?;
        self.addr_phase = false;
        Ok(())
    }

    /// One run of adjacent `Write` operations (one START, no STOP in between).
    /// With no data at all this is an address probe.
    async fn write_run(&mut self, address: u8, run: &[Operation<'_>], stop: bool) -> Result<(), Error> {
        let r = T::regs();
        self.start_address(address, false).await?;
        Self::clear_addr(&r);

        let mut sent = false;
        for op in run {
            if let Operation::Write(data) = op {
                for &b in data.iter() {
                    self.wait(Wake::Buffer, |s| s.tx_e()).await?;
                    r.datar().write(|v| v.set_datar(b));
                    sent = true;
                }
            }
        }
        if sent {
            self.wait(Wake::Event, |s| s.btf()).await?;
        }
        if stop {
            r.ctlr1().modify(|v| v.set_stop(true));
        }
        Ok(())
    }

    /// One run of adjacent `Read` operations, read as a single byte stream:
    /// ACK everything, NACK the last byte.
    ///
    /// The 1-, 2- and 3-byte endings follow the reference-manual sequences.
    /// The register writes that are time-critical run in a critical section;
    /// every `await` sits on a flag that stretches SCL (BTF) or has no deadline.
    async fn read_run(&mut self, address: u8, run: &mut [Operation<'_>], stop: bool) -> Result<(), Error> {
        let r = T::regs();
        let total: usize = run.iter().map(|op| op_info(op).1).sum();
        let mut sink = Sink {
            ops: run,
            op: 0,
            pos: 0,
        };

        self.start_address(address, true).await?;

        match total {
            1 => {
                critical_section::with(|_| {
                    r.ctlr1().modify(|v| v.set_ack(false));
                    Self::clear_addr(&r);
                    if stop {
                        r.ctlr1().modify(|v| v.set_stop(true));
                    }
                });
                self.wait(Wake::Buffer, |s| s.rx_ne()).await?;
                sink.put(r.datar().read().datar() as u8);
            }
            2 => {
                r.ctlr1().modify(|v| v.set_pos(true));
                critical_section::with(|_| {
                    Self::clear_addr(&r);
                    r.ctlr1().modify(|v| v.set_ack(false));
                });
                self.wait(Wake::Event, |s| s.btf()).await?;
                let (a, b) = critical_section::with(|_| {
                    if stop {
                        r.ctlr1().modify(|v| v.set_stop(true));
                    }
                    (r.datar().read().datar() as u8, r.datar().read().datar() as u8)
                });
                sink.put(a);
                sink.put(b);
            }
            _ => {
                Self::clear_addr(&r);
                for _ in 0..total - 3 {
                    self.wait(Wake::Buffer, |s| s.rx_ne()).await?;
                    sink.put(r.datar().read().datar() as u8);
                }
                // N-2 in DR, N-1 in the shift register, SCL stretched.
                self.wait(Wake::Event, |s| s.btf()).await?;
                let (a, b) = critical_section::with(|_| {
                    r.ctlr1().modify(|v| v.set_ack(false));
                    let a = r.datar().read().datar() as u8;
                    if stop {
                        r.ctlr1().modify(|v| v.set_stop(true));
                    }
                    (a, r.datar().read().datar() as u8)
                });
                sink.put(a);
                sink.put(b);
                self.wait(Wake::Buffer, |s| s.rx_ne()).await?;
                sink.put(r.datar().read().datar() as u8);
            }
        }

        r.ctlr1().modify(|v| {
            v.set_ack(true);
            v.set_pos(false);
        });
        Ok(())
    }

    /// Runs an `embedded-hal` transaction.
    ///
    /// Adjacent operations of the same direction are merged (no repeated
    /// START), a direction change produces a repeated START, and a single
    /// STOP ends the transaction. Empty operations are skipped; a transaction
    /// made only of empty writes is an address probe.
    pub(crate) async fn run(&mut self, address: u8, ops: &mut [Operation<'_>], irq: bool) -> Result<(), Error> {
        if address > 0x7f {
            return Err(Error::InvalidArgument);
        }
        self.irq = irq && cfg!(feature = "i2c-irq");
        if self.in_flight {
            self.recover(); // previous future was dropped mid-flight
        } else {
            self.reset_state();
        }
        self.in_flight = true;
        self.wait_not_busy().await?;
        let result = self.run_ops(address, ops).await;
        self.in_flight = false;
        result
    }

    async fn run_ops(&mut self, address: u8, ops: &mut [Operation<'_>]) -> Result<(), Error> {
        if ops.iter().all(|op| op_info(op).1 == 0) {
            if ops.iter().any(|op| matches!(op, Operation::Write(_))) {
                return self.write_run(address, &[], true).await;
            }
            return Ok(());
        }

        let mut i = 0;
        while i < ops.len() {
            let (is_read, len) = op_info(&ops[i]);
            if len == 0 {
                i += 1;
                continue;
            }
            // Extend the run over same-direction (or empty) operations.
            let mut j = i + 1;
            while j < ops.len() {
                let (r, l) = op_info(&ops[j]);
                if l != 0 && r != is_read {
                    break;
                }
                j += 1;
            }
            let stop = ops[j..].iter().all(|op| op_info(op).1 == 0);

            let run = &mut ops[i..j];
            if is_read {
                self.read_run(address, run, stop).await?;
            } else {
                self.write_run(address, run, stop).await?;
            }
            i = j;
        }
        Ok(())
    }
}

async fn wait_poll<T: Instance>(mut polls: u32, addr_phase: bool, cond: impl Fn(Star1) -> bool) -> Result<(), Error> {
    let r = T::regs();
    poll_fn(|cx| {
        let s = r.star1().read();
        if let Some(e) = decode_error(s, addr_phase) {
            return Poll::Ready(Err(e));
        }
        if cond(s) {
            return Poll::Ready(Ok(()));
        }
        if polls == 0 {
            return Poll::Ready(Err(Error::Timeout));
        }
        polls -= 1;
        cx.waker().wake_by_ref();
        Poll::Pending
    })
    .await
}

impl<T: Instance, SCL: SclPin<T>, SDA: SdaPin<T>> ErrorType for I2c<T, SCL, SDA> {
    type Error = Error;
}

/// Blocking implementation for synchronous drivers: same state machine,
/// spinning on the status registers, never using interrupts.
impl<T: Instance, SCL: SclPin<T>, SDA: SdaPin<T>> BlockingI2c for I2c<T, SCL, SDA> {
    fn transaction(&mut self, address: u8, operations: &mut [Operation<'_>]) -> Result<(), Error> {
        block_on(self.run(address, operations, false))
    }
}

/// Non-blocking implementation: other tasks run while a transfer is in flight.
///
/// # Cancel safety
///
/// Dropping a transaction future is safe: the next transaction recovers the
/// controller before it starts.
impl<T: Instance, SCL: SclPin<T>, SDA: SdaPin<T>> AsyncI2c for I2c<T, SCL, SDA> {
    async fn transaction(&mut self, address: u8, operations: &mut [Operation<'_>]) -> Result<(), Error> {
        self.run(address, operations, true).await
    }
}

// ───────────────────────── Interrupt-driven waits ─────────────────────────

/// The handler only masks the sources and wakes the task; the task re-reads
/// the flags itself. Flags are never cleared from the handler.
#[cfg(feature = "i2c-irq")]
#[allow(non_camel_case_types, non_snake_case)]
mod irq {
    use super::*;
    use core::cell::RefCell;
    use critical_section::Mutex;

    #[allow(non_camel_case_types)]
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    enum I2cInterrupt {
        I2C1_EV = 47,
        I2C1_ER = 48,
        I2C2_EV = 49,
        I2C2_ER = 50,
    }

    unsafe impl riscv::InterruptNumber for I2cInterrupt {
        const MAX_INTERRUPT_NUMBER: usize = 50;
        fn number(self) -> usize {
            self as usize
        }
        fn from_number(value: usize) -> Result<Self, riscv::result::Error> {
            match value {
                47 => Ok(Self::I2C1_EV),
                48 => Ok(Self::I2C1_ER),
                49 => Ok(Self::I2C2_EV),
                50 => Ok(Self::I2C2_ER),
                _ => Err(riscv::result::Error::InvalidVariant(value)),
            }
        }
    }

    unsafe impl riscv::ExternalInterruptNumber for I2cInterrupt {}


    static WAKERS: [Mutex<RefCell<Option<Waker>>>; 2] =
        [Mutex::new(RefCell::new(None)), Mutex::new(RefCell::new(None))];

    pub(super) fn pfic_enable(irq: u16) {
        const IENR: *mut u32 = 0xE000_E100 as *mut u32;
        unsafe { IENR.add((irq / 32) as usize).write_volatile(1 << (irq % 32)) };
    }

    fn arm(r: &Regs, ev: Wake) {
        r.ctlr2().modify(|v| {
            v.set_itevten(true);
            v.set_iterren(true);
            v.set_itbufen(matches!(ev, Wake::Buffer));
        });
    }

    pub(super) async fn wait<T: Instance>(
        ev: Wake,
        addr_phase: bool,
        cond: impl Fn(Star1) -> bool,
    ) -> Result<(), Error> {
        let r = T::regs();
        poll_fn(|cx| {
            critical_section::with(|cs| {
                let s = r.star1().read();
                if let Some(e) = decode_error(s, addr_phase) {
                    return Poll::Ready(Err(e));
                }
                if cond(s) {
                    return Poll::Ready(Ok(()));
                }
                // Register BEFORE unmasking: the handler cannot be missed.
                let mut slot = WAKERS[T::INDEX].borrow_ref_mut(cs);
                match &*slot {
                    Some(w) if w.will_wake(cx.waker()) => {}
                    _ => *slot = Some(cx.waker().clone()),
                }
                arm(&r, ev);
                Poll::Pending
            })
        })
        .await
    }

    fn on_interrupt<T: Instance>() {
        T::regs().ctlr2().modify(|v| {
            v.set_itevten(false);
            v.set_iterren(false);
            v.set_itbufen(false);
        });
        critical_section::with(|cs| {
            if let Some(w) = WAKERS[T::INDEX].borrow_ref_mut(cs).take() {
                w.wake();
            }
        });
    }

    #[crate::external_interrupt(I2cInterrupt::I2C1_EV)]
    #[allow(non_snake_case)]
    fn I2C1_EV() {
        on_interrupt::<I2c1>()
    }

    #[crate::external_interrupt(I2cInterrupt::I2C1_ER)]
    #[allow(non_snake_case)]
    fn I2C1_ER() {
        on_interrupt::<I2c1>()
    }

    #[crate::external_interrupt(I2cInterrupt::I2C2_EV)]
    #[allow(non_snake_case)]
    fn I2C2_EV() {
        on_interrupt::<I2c2>()
    }

    #[crate::external_interrupt(I2cInterrupt::I2C2_ER)]
    #[allow(non_snake_case)]
    fn I2C2_ER() {
        on_interrupt::<I2c2>()
    }
}
