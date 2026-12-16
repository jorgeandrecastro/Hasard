//! I2C master driver for the BL616 (controller `I2C0`).
//!
//! The driver is **async-first**: all bus logic lives in a single `async`
//! state machine, and both [`embedded_hal_async::i2c::I2c`] (non-blocking) and
//! [`embedded_hal::i2c::I2c`] (blocking, for synchronous drivers) are
//! implemented on top of it.
//!
//! It is a general-purpose peripheral driver: it knows nothing about any
//! particular device.
//!
//! # Example
//!
//! ```rust,ignore
//! use embedded_hal_async::i2c::I2c as _;
//! use hasard_bl61x_hal::i2c::{Config, I2c0};
//! use hasard_bl61x_hal::time::{khz, mhz};
//!
//! // SCL = GPIO14, SDA = GPIO11, XCLK = 40 MHz (already running), 100 kHz.
//! let cfg = Config::new(mhz(40)).frequency(khz(100));
//! let mut i2c = I2c0::new(pac_i2c0, pac_glb, cfg)?;
//!
//! let mut id = [0u8; 1];
//! i2c.write_read(0x76, &[0xD0], &mut id).await?;
//! ```
//!
//! # Configuration
//!
//! [`Config`] is `#[non_exhaustive]` and built with chained methods, so new
//! settings can be added without breaking existing code. The XCLK frequency
//! has no safe default and must be given to [`Config::new`].
//!
//! # Hardware model and its limits
//!
//! Unlike the ESP32-C3, the BL616 controller has no command list. A transfer
//! is one *packet* of 1..=256 bytes in a single direction, with an optional
//! sub-address of at most four bytes sent before a repeated-START read. The
//! driver therefore maps an `embedded-hal` transaction onto exactly one
//! packet:
//!
//! - adjacent writes are merged; adjacent reads are merged;
//! - empty operations are skipped;
//! - `write(..)` followed by `read(..)` becomes a sub-address read (writes of
//!   at most 4 bytes in total);
//! - everything else (a write after a read, more than 256 bytes, address-only
//!   probes) returns [`Error::Unsupported`] **before touching the bus**, so
//!   that a transaction is never silently split into two with an extra STOP.
//!
//! The controller does not tell whether a NACK hit the address or a data
//! byte, so NACKs are reported as [`NoAcknowledgeSource::Unknown`].
//!
//! # Async behaviour
//!
//! Without the `i2c-irq` feature this driver uses cooperative polling:
//! the task yields to the executor on every poll and the timeout is
//! expressed in polls (see [`I2c0::with_timeout_polls`]). With `i2c-irq`,
//! async waits park on the I2C0 CLIC interrupt (line 48) instead: the
//! handler only masks the peripheral sources, records the event and
//! wakes the task, and the future re-reads the status registers when it
//! is polled again. The blocking implementation always spins on the
//! status registers through the same state machine (with `i2c-irq` it
//! still makes progress by spinning while interrupts also fire).
//!
//! # Error recovery and cancellation
//!
//! After any error that happened on the bus (NACK, arbitration loss, FIFO
//! error, timeout) the controller is reset and reconfigured, preceded by a
//! **bus clear**: if a slave holds SDA low, up to 9 SCL pulses and a STOP are
//! generated so that it lets go. It costs almost nothing when SDA is already
//! high. It also runs once in [`I2c0::new`], since a slave can be stuck from
//! before an MCU reset. Call [`I2c0::recover_bus`] to force it.
//!
//! Dropping a transaction future mid-flight is safe: the controller is reset
//! immediately, and the next transaction runs the full recovery.
//!
//! # Wiring
//!
//! SDA and SCL need external pull-up resistors (typically 2.2 kΩ – 4.7 kΩ).
//! The internal pull-ups are a fallback only.

use core::fmt;
use core::future::{Future, poll_fn};
use core::hint::spin_loop;
use core::pin::pin;
use core::task::{Context, Poll, Waker};

#[cfg(feature = "i2c-irq")]
use core::cell::RefCell;
#[cfg(feature = "i2c-irq")]
use core::sync::atomic::{AtomicBool, Ordering};

use embedded_hal::i2c::{ErrorKind, ErrorType, NoAcknowledgeSource, Operation};

use crate::pac;
use crate::time::Hertz;

/// Default timeout, in status polls (see [`I2c0::with_timeout_polls`]).
const DEFAULT_TIMEOUT_POLLS: u32 = 2_000_000;
/// Largest packet the controller can move in one transfer.
const MAX_PACKET: usize = 256;
/// Largest sub-address (bytes written before a repeated-START read).
const MAX_SUB_ADDRESS: usize = 4;
/// Highest supported SCL frequency (standard mode).
const MAX_FREQ_HZ: u32 = 100_000;
/// Number of SCL pulses of a bus clear.
const BUS_CLEAR_PULSES: u32 = 9;
/// Busy-loop iterations per half SCL period during a bus clear.
///
/// The CPU clock is not known here, so this is deliberately conservative:
/// at the BL616's 320 MHz maximum it is about 6 µs or more (<= ~80 kHz),
/// and a slower CPU only makes the pulses slower, which is always legal.
const BUS_CLEAR_SPINS: u32 = 2_000;
/// `func_sel` value that routes a pad to I2C0 (SDK-validated).
const FUNC_I2C: u8 = 5;
/// `func_sel` value that makes a pad a software-controlled GPIO.
const FUNC_GPIO: u8 = 11;

/// Waker of the task currently parked in an interrupt-driven wait.
#[cfg(feature = "i2c-irq")]
static IRQ_WAKER: critical_section::Mutex<RefCell<Option<Waker>>> =
    critical_section::Mutex::new(RefCell::new(None));
/// Set by the handler before waking, so a wakeup that raced with waker
/// registration is not lost.
#[cfg(feature = "i2c-irq")]
static IRQ_EVENT: AtomicBool = AtomicBool::new(false);

#[cfg(feature = "i2c-irq")]
fn take_irq_waker() -> Option<Waker> {
    critical_section::with(|cs| IRQ_WAKER.borrow(cs).borrow_mut().take())
}

#[cfg(feature = "i2c-irq")]
fn clear_irq_state() {
    IRQ_EVENT.store(false, Ordering::SeqCst);
    let _ = take_irq_waker();
}

/// Unmasks the sources an interrupt-driven wait can make progress on.
///
/// Read-modify-write is essential: the interrupt register also holds
/// per-source *enable* bits (24:29, reset to 1), and a full-register
/// write would clear them and silence the peripheral's interrupt output
/// for good.
#[cfg(feature = "i2c-irq")]
fn arm_interrupts(regs: &pac::i2c::RegisterBlock) {
    // Full write, never read-modify-write: state bits (0:5) are
    // write-1-to-clear, so a RMW writes the latched 1s back and clears a
    // just-raised transfer-end state; the final wait would then never see
    // it (deterministic hang, verified by analysis on hardware symptoms).
    // Write: state bits 0, clear bits 0, enable bits preserved (24:29),
    // mask bits 0 (unmask).
    let enables = regs.interrupt().read().bits() & 0x3F00_0000;
    regs.interrupt().write(|w| unsafe { w.bits(enables) });
}

/// I2C0 CLIC handler entry point, called from `crate::interrupt`.
///
/// Masks every source, records the event and wakes the parked task.
///
/// The mask write is a full-register write with a precisely chosen value:
/// - state bits (0:5) are written as 0. They are effectively
///   write-1-to-clear: a read-modify-write writes the latched 1s back and
///   clears a just-raised transfer-end state before the task polls it
///   (verified on BL616 hardware);
/// - clear bits (16, 19, 20) are written as 0: the task observes the
///   latched state, it clears on completion;
/// - per-source enable bits (24:29) are read and written back
///   unchanged: they reset to 1 and a plain write of 0 would silence
///   the peripheral's interrupt output for good;
/// - mask bits (8:13) are written as 1 so the level-triggered line drops
///   (the CLIC pending bit mirrors a level input, so leaving the source
///   asserted would re-trap at `mret` and starve the main context,
///   verified on hardware).
#[cfg(feature = "i2c-irq")]
pub(crate) extern "C" fn handle_irq() {
    let regs = unsafe { pac::I2c0::steal() };
    let enables = regs.interrupt().read().bits() & 0x3F00_0000;
    regs.interrupt().write(|w| unsafe { w.bits(enables | 0x0000_3F00) });
    IRQ_EVENT.store(true, Ordering::SeqCst);
    if let Some(waker) = take_irq_waker() {
        waker.wake();
    }
}

/// I2C configuration.
///
/// The default is a 100 kHz bus with the internal pull-ups on. Settings are
/// changed with chained methods:
///
/// ```rust,ignore
/// let cfg = Config::new(mhz(40)).internal_pullups(false);
/// ```
///
/// The struct is `#[non_exhaustive]`: fields can be read and assigned, but it
/// cannot be built with a struct literal, so adding a setting is never a
/// breaking change.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub struct Config {
    /// SCL frequency (standard mode, up to 100 kHz). Default: 100 kHz.
    pub frequency: Hertz,
    /// Actual, already-running XCLK frequency. No default.
    pub xclk: Hertz,
    /// Enable the internal pull-ups on SCL (GPIO14) and SDA (GPIO11).
    /// Default: `true`. They are a fallback only; use external resistors.
    pub internal_pullups: bool,
}

impl Config {
    /// Default configuration for a given XCLK frequency (usable in `const`).
    pub const fn new(xclk: Hertz) -> Self {
        Self {
            frequency: Hertz::hz(MAX_FREQ_HZ),
            xclk,
            internal_pullups: true,
        }
    }

    /// Sets the SCL frequency (1 kHz ..= 100 kHz, subject to XCLK).
    #[must_use]
    pub const fn frequency(mut self, frequency: Hertz) -> Self {
        self.frequency = frequency;
        self
    }

    /// Sets the XCLK frequency.
    #[must_use]
    pub const fn xclk(mut self, xclk: Hertz) -> Self {
        self.xclk = xclk;
        self
    }

    /// Enables or disables the internal pull-ups.
    #[must_use]
    pub const fn internal_pullups(mut self, enabled: bool) -> Self {
        self.internal_pullups = enabled;
        self
    }
}

/// I2C configuration and transfer errors.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    /// Generic bus error (returned by [`I2c0::recover_bus`] if SDA could not
    /// be released).
    Bus,
    /// Another master won arbitration.
    ArbitrationLost,
    /// The target did not acknowledge an address or data byte. The
    /// controller cannot tell which: the source is always `Unknown`.
    NoAcknowledge,
    /// The hardware FIFO reported an error.
    Fifo,
    /// The controller did not progress within the polling budget.
    Timeout,
    /// The controller cannot represent this transaction without an extra
    /// STOP. Nothing was sent.
    Unsupported,
    /// Invalid address, frequency, XCLK or configuration.
    InvalidArgument,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Error::Bus => "bus error",
            Error::ArbitrationLost => "arbitration lost",
            Error::NoAcknowledge => "no acknowledge",
            Error::Fifo => "fifo error",
            Error::Timeout => "timeout",
            Error::Unsupported => "unsupported transaction shape",
            Error::InvalidArgument => "invalid argument",
        };
        f.write_str(s)
    }
}

/// Maps the driver errors to the generic `embedded-hal` error kinds.
///
/// | Driver error | `ErrorKind` |
/// |--------------|-------------|
/// | `Bus` | `Bus` |
/// | `ArbitrationLost` | `ArbitrationLoss` |
/// | `NoAcknowledge` | `NoAcknowledge(Unknown)` |
/// | `Fifo` | `Overrun` |
/// | `Timeout`, `Unsupported`, `InvalidArgument` | `Other` |
impl embedded_hal::i2c::Error for Error {
    fn kind(&self) -> ErrorKind {
        match self {
            Self::Bus => ErrorKind::Bus,
            Self::ArbitrationLost => ErrorKind::ArbitrationLoss,
            Self::NoAcknowledge => ErrorKind::NoAcknowledge(NoAcknowledgeSource::Unknown),
            Self::Fifo => ErrorKind::Overrun,
            Self::Timeout | Self::Unsupported | Self::InvalidArgument => ErrorKind::Other,
        }
    }
}

/// Minimal executor used to run the shared async state machine in blocking mode.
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

/// I2C0 together with the GLB registers used to configure its clock and pins.
///
/// Implements [`embedded_hal_async::i2c::I2c`] and [`embedded_hal::i2c::I2c`].
/// All operations take `&mut self`.
pub struct I2c0 {
    i2c: pac::I2c0,
    glb: pac::Glb,
    config: Config,
    timings: (u32, u32, u32),
    timeout_polls: u32,
    /// A transfer is in flight. Still set at the start of the next one if the
    /// previous future was dropped.
    in_flight: bool,
}

impl I2c0 {
    /// Configures I2C0 on GPIO14 (SCL) and GPIO11 (SDA).
    ///
    /// `config.xclk` must be the actual already-running XCLK frequency: this
    /// does not start an oscillator or initialise the system clock. Both I2C
    /// controllers share the clock configured here. Takes ownership of GLB to
    /// prevent other safe code from changing the shared clock or these pins.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidArgument`] if XCLK or the frequency cannot be
    /// represented by the bus timing registers.
    ///
    /// # Notes
    ///
    /// - A stuck bus is cleared first (see the module docs). This is silent:
    ///   call [`I2c0::recover_bus`] if you want to know whether it worked.
    /// - The bus needs external pull-up resistors.
    pub fn new(i2c: pac::I2c0, glb: pac::Glb, config: Config) -> Result<Self, Error> {
        let timings = timing(config.xclk.0, config.frequency.0)?;
        let this = Self {
            i2c,
            glb,
            config,
            timings,
            timeout_polls: DEFAULT_TIMEOUT_POLLS,
            in_flight: false,
        };
        let _bus_free = this.init();
        // Bind (which enables the CLIC line and global interrupts) only
        // after the controller is configured and all its interrupt
        // sources are masked: binding first let a stale peripheral
        // interrupt trap before the controller was even initialised.
        #[cfg(feature = "i2c-irq")]
        crate::interrupt::bind(
            crate::interrupt::ExternalInterrupt::I2C0,
            handle_irq,
            crate::interrupt::Priority::DEFAULT,
        );
        Ok(this)
    }

    /// Sets the maximum number of status polls per hardware wait before
    /// [`Error::Timeout`] is returned (minimum 1).
    ///
    /// The budget is renewed for every wait (FIFO space, FIFO data, end of
    /// transfer), so it bounds the time *without progress*, not the whole
    /// transfer. In blocking mode one poll is one tight-loop iteration; in
    /// async mode one poll is one executor turn.
    #[must_use]
    pub fn with_timeout_polls(mut self, polls: u32) -> Self {
        self.timeout_polls = polls.max(1);
        self
    }

    /// Frees the bus and reinitialises the controller.
    ///
    /// Generates up to 9 SCL pulses plus a STOP if a slave holds SDA low, then
    /// resets and reconfigures the controller. Use it when a device stops
    /// answering; it is also what the driver does by itself after an error.
    ///
    /// Returns [`Error::Bus`] if SDA is still low afterwards (a really stuck
    /// slave, a short, or missing pull-ups). The controller is reinitialised
    /// in every case.
    pub fn recover_bus(&mut self) -> Result<(), Error> {
        if self.recover() { Ok(()) } else { Err(Error::Bus) }
    }

    /// Returns the owned peripherals after disabling the controller.
    pub fn release(self) -> (pac::I2c0, pac::Glb) {
        reset(&self.i2c);
        (self.i2c, self.glb)
    }

    /// Brings the controller back to a pristine state. Returns `true` if SDA
    /// was released.
    fn recover(&mut self) -> bool {
        self.in_flight = false;
        self.init()
    }

    /// Bus clear, then full controller configuration. Returns `true` if SDA
    /// was high at the end of the bus clear.
    fn init(&self) -> bool {
        // A slave stuck on SDA is not fixed by any controller reset: free the
        // bus first. This takes the pads as GPIOs; `configure` routes them
        // back to the controller.
        let bus_free = self.bus_clear();
        self.configure();
        bus_free
    }

    /// Generates up to 9 SCL pulses and a STOP if SDA is held low.
    fn bus_clear(&self) -> bool {
        let glb = &self.glb;
        let pu = self.config.internal_pullups;

        // Pads as software GPIOs, output register 0, driver released.
        // The line is driven low with OE = 1 and released (pull-up) with
        // OE = 0, which emulates open-drain.
        glb.gpio_cfg14().modify(|_, w| unsafe {
            w.reg_gpio_14_func_sel().bits(FUNC_GPIO);
            w.reg_gpio_14_mode().bits(0);
            w.reg_gpio_14_ie().set_bit();
            w.reg_gpio_14_pu().bit(pu);
            w.reg_gpio_14_o().clear_bit();
            w.reg_gpio_14_oe().clear_bit();
            w
        });
        glb.gpio_cfg11().modify(|_, w| unsafe {
            w.reg_gpio_11_func_sel().bits(FUNC_GPIO);
            w.reg_gpio_11_mode().bits(0);
            w.reg_gpio_11_ie().set_bit();
            w.reg_gpio_11_pu().bit(pu);
            w.reg_gpio_11_o().clear_bit();
            w.reg_gpio_11_oe().clear_bit();
            w
        });

        let scl = |low: bool| glb.gpio_cfg14().modify(|_, w| w.reg_gpio_14_oe().bit(low));
        let sda = |low: bool| glb.gpio_cfg11().modify(|_, w| w.reg_gpio_11_oe().bit(low));
        let sda_high = || glb.gpio_cfg11().read().reg_gpio_11_i().bit_is_set();
        let pause = || {
            for _ in 0..BUS_CLEAR_SPINS {
                spin_loop();
            }
        };

        scl(false);
        sda(false);
        pause();
        if sda_high() {
            return true; // nothing is stuck: leave the bus alone
        }

        for _ in 0..BUS_CLEAR_PULSES {
            scl(true);
            pause();
            scl(false);
            pause();
            if sda_high() {
                break;
            }
        }

        // STOP: SDA goes from low to high while SCL is high.
        scl(true);
        pause();
        sda(true);
        pause();
        scl(false);
        pause();
        sda(false);
        pause();

        sda_high()
    }

    /// Clock, pins, bus timing and controller reset.
    fn configure(&self) {
        let glb = &self.glb;
        let i2c = &self.i2c;
        let pu = self.config.internal_pullups;

        glb.cgen_cfg1().modify(|_, w| w.cgen_s1a_i2c().set_bit());
        glb.i2c_cfg0().modify(|_, w| w.i2c_clk_en().clear_bit());
        glb.i2c_cfg0().modify(|_, w| unsafe {
            w.i2c_clk_sel().set_bit();
            w.i2c_clk_div().bits(0);
            w.i2c_clk_en().set_bit()
        });
        glb.gpio_cfg14().write(|w| unsafe {
            w.reg_gpio_14_ie().set_bit();
            w.reg_gpio_14_smt().set_bit();
            w.reg_gpio_14_drv().bits(1);
            w.reg_gpio_14_pu().bit(pu);
            w.reg_gpio_14_func_sel().bits(FUNC_I2C);
            w.reg_gpio_14_int_mask().set_bit();
            w.reg_gpio_14_mode().bits(1)
        });
        glb.gpio_cfg11().write(|w| unsafe {
            w.reg_gpio_11_ie().set_bit();
            w.reg_gpio_11_smt().set_bit();
            w.reg_gpio_11_drv().bits(1);
            w.reg_gpio_11_pu().bit(pu);
            w.reg_gpio_11_func_sel().bits(FUNC_I2C);
            w.reg_gpio_11_int_mask().set_bit();
            w.reg_gpio_11_mode().bits(1)
        });

        reset(i2c);
        let (data, start, stop) = self.timings;
        i2c.period_data().write(|w| unsafe { w.bits(data) });
        i2c.period_start().write(|w| unsafe { w.bits(start) });
        i2c.period_stop().write(|w| unsafe { w.bits(stop) });
    }

    /// Runs one `embedded-hal` transaction.
    async fn transfer(&mut self, address: u8, operations: &mut [Operation<'_>]) -> Result<(), Error> {
        if address > 0x7f {
            return Err(Error::InvalidArgument);
        }
        // Shape errors are reported before touching the bus or the state.
        let plan = plan(operations)?;

        if self.in_flight {
            // The previous transaction future was dropped mid-flight.
            self.recover();
        }
        #[cfg(feature = "i2c-irq")]
        clear_irq_state();
        self.in_flight = true;
        let result = self.run(address, &plan, operations).await;
        self.in_flight = false;
        #[cfg(feature = "i2c-irq")]
        clear_irq_state();
        if result.is_err() {
            self.recover();
        }
        result
    }

    async fn run(&self, address: u8, plan: &Plan, operations: &mut [Operation<'_>]) -> Result<(), Error> {
        let mut data = [0u8; MAX_PACKET];
        let mut sub = [0u8; MAX_SUB_ADDRESS];
        let mut offset = 0;
        for op in operations.iter() {
            if let Operation::Write(bytes) = op {
                if plan.read && plan.write_len != 0 {
                    sub[offset..offset + bytes.len()].copy_from_slice(bytes);
                } else {
                    data[offset..offset + bytes.len()].copy_from_slice(bytes);
                }
                offset += bytes.len();
            }
        }

        let regs = &self.i2c;
        let polls = self.timeout_polls;
        reset(regs);
        #[cfg(feature = "i2c-irq")]
        arm_interrupts(regs);
        // Resets the controller on every exit path, including cancellation.
        let _guard = TransferGuard(regs);
        if plan.write_len != 0 && plan.read {
            regs.sub_address().write(|w| unsafe { w.bits(u32::from_le_bytes(sub)) });
        }
        regs.config().write(|w| unsafe {
            w.clock_synchronize().enable();
            w.slave_address().bits(u16::from(address));
            w.packet_length().bits((plan.data_len - 1) as u8);
            w.transfer_direction().bit(plan.read);
            if plan.read && plan.write_len != 0 {
                w.sub_address_enable().enable();
                w.sub_address_length().bits((plan.write_len - 1) as u8);
            }
            w
        });

        if plan.read {
            regs.config().modify(|_, w| w.master_enable().enable());
            for chunk in data[..plan.data_len].chunks_mut(4) {
                wait(regs, polls, || regs.fifo_config_1().read().receive_count().bits() != 0).await?;
                let word = regs.data_read().read().bits().to_le_bytes();
                chunk.copy_from_slice(&word[..chunk.len()]);
            }
        } else {
            for (index, chunk) in data[..plan.data_len].chunks(4).enumerate() {
                wait(regs, polls, || regs.fifo_config_1().read().transmit_count().bits() != 0).await?;
                let mut word = [0u8; 4];
                word[..chunk.len()].copy_from_slice(chunk);
                regs.data_write().write(|w| unsafe { w.bits(u32::from_le_bytes(word)) });
                if index == 0 {
                    regs.config().modify(|_, w| w.master_enable().enable());
                }
            }
        }
        wait(regs, polls, || {
            regs.interrupt().read().transfer_end_state().is_has_interrupt() && regs.bus_busy().read().busy().is_idle()
        })
        .await?;

        if plan.read {
            offset = 0;
            for op in operations.iter_mut() {
                if let Operation::Read(bytes) = op {
                    bytes.copy_from_slice(&data[offset..offset + bytes.len()]);
                    offset += bytes.len();
                }
            }
        }
        Ok(())
    }
}

impl ErrorType for I2c0 {
    type Error = Error;
}

/// Non-blocking implementation: other tasks run while a transfer is in flight.
///
/// Cooperative polling without `i2c-irq`; interrupt-driven waits on the
/// I2C0 CLIC line with it.
///
/// # Cancel safety
///
/// Dropping a transaction future before it completes is safe: the controller
/// is reset on drop and the next transaction runs a full recovery.
impl embedded_hal_async::i2c::I2c for I2c0 {
    async fn transaction(&mut self, address: u8, operations: &mut [Operation<'_>]) -> Result<(), Error> {
        self.transfer(address, operations).await
    }
}

/// Blocking implementation, for synchronous `embedded-hal` drivers.
///
/// Runs the same state machine, spinning on the status registers.
impl embedded_hal::i2c::I2c for I2c0 {
    fn transaction(&mut self, address: u8, operations: &mut [Operation<'_>]) -> Result<(), Error> {
        block_on(self.transfer(address, operations))
    }
}

/// How an `embedded-hal` transaction maps onto one controller packet.
#[derive(Debug)]
struct Plan {
    /// The packet is a read (possibly preceded by a sub-address).
    read: bool,
    /// Bytes written: the whole packet for a write, the sub-address for a read.
    write_len: usize,
    /// Bytes moved in the data phase.
    data_len: usize,
}

/// Maps a transaction onto one packet, or rejects it with
/// [`Error::Unsupported`].
fn plan(ops: &[Operation<'_>]) -> Result<Plan, Error> {
    let mut write_len = 0usize;
    let mut read_len = 0usize;
    let mut read = false;
    for op in ops {
        match op {
            // Empty operations carry no data and are skipped.
            Operation::Write([]) => {}
            Operation::Read([]) => {}
            Operation::Write(bytes) if !read => {
                write_len = write_len.checked_add(bytes.len()).ok_or(Error::Unsupported)?;
            }
            Operation::Read(bytes) => {
                read = true;
                read_len = read_len.checked_add(bytes.len()).ok_or(Error::Unsupported)?;
            }
            // A write after a read would need a second packet.
            Operation::Write(_) => return Err(Error::Unsupported),
        }
    }
    let data_len = if read { read_len } else { write_len };
    if data_len == 0 || data_len > MAX_PACKET || (read && write_len > MAX_SUB_ADDRESS) {
        return Err(Error::Unsupported);
    }
    Ok(Plan {
        read,
        write_len,
        data_len,
    })
}

/// Computes the `(period_data, period_start, period_stop)` register values.
fn timing(clock: u32, frequency: u32) -> Result<(u32, u32, u32), Error> {
    if frequency == 0 || frequency > MAX_FREQ_HZ {
        return Err(Error::InvalidArgument);
    }
    let cycles = (u64::from(clock) + u64::from(frequency) - 1) / u64::from(frequency);
    if cycles < 20 {
        return Err(Error::InvalidArgument);
    }
    let p0 = (cycles + 2) / 4;
    let p1 = p0;
    let p2 = cycles / 2 - p0;
    let p3 = cycles - p0 - p1 - p2;
    if p1 < 5 || [p0, p1, p2, p3, p0 + p3, p1 + p2].iter().any(|&p| p == 0 || p > 256) {
        return Err(Error::InvalidArgument);
    }
    let pack =
        |p: [u64; 4]| -> u32 { (p[0] as u32) | ((p[1] as u32) << 8) | ((p[2] as u32) << 16) | ((p[3] as u32) << 24) };
    Ok((
        pack([p0 - 1, (p1 - 4).max(1), p2 - 1, p3 - 1]),
        pack([p0 - 1, p0 + p3 - 1, p1 + p2 - 1, p3 - 1]),
        pack([p0 - 1, p1 + p2 - 1, p0 - 1, p3 - 1]),
    ))
}

/// Disables the controller, flushes both FIFOs and clears pending events.
fn reset(regs: &pac::i2c::RegisterBlock) {
    regs.config().modify(|_, w| w.master_enable().disable());
    regs.fifo_config_0()
        .write(|w| w.transmit_clear().clear().receive_clear().clear());
    // Full write with a precise value (no RMW: state bits are
    // write-1-to-clear and must not be written back as 1):
    // mask all sources (bits 8:13 = 1), clear latched END/NAK/ARB
    // (bits 16, 19, 20 = 1), preserve the enable bits (24:29).
    let enables = regs.interrupt().read().bits() & 0x3F00_0000;
    regs.interrupt().write(|w| unsafe {
        w.bits(enables | 0x0000_3F00 | (1 << 16) | (1 << 19) | (1 << 20))
    });
}

/// Resets the controller when a transfer ends or its future is dropped.
struct TransferGuard<'a>(&'a pac::i2c::RegisterBlock);

impl Drop for TransferGuard<'_> {
    fn drop(&mut self) {
        reset(self.0);
        #[cfg(feature = "i2c-irq")]
        clear_irq_state();
    }
}

/// Polls until `ready()` or an error event. Errors are tested before
/// completion. `timeout` is the number of polls allowed for this wait.
#[cfg(not(feature = "i2c-irq"))]
async fn wait(regs: &pac::i2c::RegisterBlock, timeout: u32, ready: impl Fn() -> bool) -> Result<(), Error> {
    let mut remaining = timeout;
    poll_fn(|cx| {
        let status = regs.interrupt().read();
        if status.arbitrate_lost_state().is_has_interrupt() {
            return Poll::Ready(Err(Error::ArbitrationLost));
        }
        if status.not_acknowledged_state().is_has_interrupt() {
            return Poll::Ready(Err(Error::NoAcknowledge));
        }
        if status.fifo_error_state().is_has_interrupt() {
            return Poll::Ready(Err(Error::Fifo));
        }
        if ready() {
            return Poll::Ready(Ok(()));
        }
        if remaining == 0 {
            return Poll::Ready(Err(Error::Timeout));
        }
        remaining -= 1;
        cx.waker().wake_by_ref();
        Poll::Pending
    })
    .await
}

/// Interrupt-driven wait: parks until the I2C0 handler wakes the task,
/// then re-checks errors/completion in poll context. The waker is
/// registered before arming the sources, and a latched event bridges
/// the race where the handler fires between registration and arming.
/// `timeout` counts polls/wakeups that return `Pending`, not wall time;
/// a sleeping executor should additionally bound the whole operation.
#[cfg(feature = "i2c-irq")]
async fn wait(regs: &pac::i2c::RegisterBlock, timeout: u32, ready: impl Fn() -> bool) -> Result<(), Error> {
    let mut remaining = timeout;
    poll_fn(|cx| {
        let status = regs.interrupt().read();
        if status.arbitrate_lost_state().is_has_interrupt() {
            let _ = take_irq_waker();
            return Poll::Ready(Err(Error::ArbitrationLost));
        }
        if status.not_acknowledged_state().is_has_interrupt() {
            let _ = take_irq_waker();
            return Poll::Ready(Err(Error::NoAcknowledge));
        }
        if status.fifo_error_state().is_has_interrupt() {
            let _ = take_irq_waker();
            return Poll::Ready(Err(Error::Fifo));
        }
        if ready() {
            let _ = take_irq_waker();
            return Poll::Ready(Ok(()));
        }
        if remaining == 0 {
            let _ = take_irq_waker();
            return Poll::Ready(Err(Error::Timeout));
        }
        remaining -= 1;

        critical_section::with(|cs| {
            *IRQ_WAKER.borrow(cs).borrow_mut() = Some(cx.waker().clone());
        });
        arm_interrupts(regs);
        if IRQ_EVENT.swap(false, Ordering::SeqCst) {
            cx.waker().wake_by_ref();
        } else if ready() {
            let _ = take_irq_waker();
            return Poll::Ready(Ok(()));
        }
        Poll::Pending
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::time::{khz, mhz};
    use embedded_hal::i2c::Error as _;

    #[test]
    fn config_defaults_and_builder() {
        let c = Config::new(mhz(40));
        assert_eq!(c.frequency, khz(100));
        assert_eq!(c.xclk, mhz(40));
        assert!(c.internal_pullups);

        let c = c.frequency(khz(50)).internal_pullups(false);
        assert_eq!(c.frequency, khz(50));
        assert!(!c.internal_pullups);
    }

    #[test]
    fn timing_rejects_unrepresentable_frequencies() {
        assert_eq!(
            timing(40_000_000, 100_000),
            Ok((0x6363_6063, 0x63c7_c763, 0x6363_c763))
        );
        assert!(timing(32_000_000, 100_000).is_ok());
        assert_eq!(timing(0, 100_000), Err(Error::InvalidArgument));
        assert_eq!(timing(40_000_000, 0), Err(Error::InvalidArgument));
        assert_eq!(timing(40_000_000, 400_000), Err(Error::InvalidArgument));
        assert_eq!(timing(40_000_000, 1_000), Err(Error::InvalidArgument));
    }

    #[test]
    fn plans_ssd1306_write_and_combined_read() {
        let payload = [0; 129];
        let p = plan(&[Operation::Write(&payload)]).unwrap();
        assert!(!p.read);
        assert_eq!(p.data_len, 129);

        let mut bytes = [0; 4];
        let p = plan(&[Operation::Write(&[1, 2]), Operation::Read(&mut bytes)]).unwrap();
        assert!(p.read);
        assert_eq!((p.write_len, p.data_len), (2, 4));
    }

    #[test]
    fn merges_adjacent_operations() {
        let p = plan(&[Operation::Write(&[1]), Operation::Write(&[2, 3])]).unwrap();
        assert_eq!((p.read, p.data_len), (false, 3));

        let mut a = [0; 2];
        let mut b = [0; 3];
        let p = plan(&[Operation::Write(&[9]), Operation::Read(&mut a), Operation::Read(&mut b)]).unwrap();
        assert_eq!((p.read, p.write_len, p.data_len), (true, 1, 5));
    }

    #[test]
    fn skips_empty_operations() {
        let mut empty: [u8; 0] = [];
        let mut bytes = [0; 2];
        let p = plan(&[
            Operation::Write(&[]),
            Operation::Write(&[7]),
            Operation::Read(&mut empty),
            Operation::Read(&mut bytes),
            Operation::Write(&[]),
        ])
        .unwrap();
        assert_eq!((p.read, p.write_len, p.data_len), (true, 1, 2));
    }

    #[test]
    fn accepts_the_packet_size_limits() {
        assert!(plan(&[Operation::Write(&[0; 256])]).is_ok());
        let mut full = [0; 256];
        assert!(plan(&[Operation::Read(&mut full)]).is_ok());
        let mut one = [0; 1];
        assert!(plan(&[Operation::Write(&[0; 4]), Operation::Read(&mut one)]).is_ok());
    }

    #[test]
    fn rejects_transactions_the_hardware_cannot_preserve() {
        let mut bytes = [0; 1];
        assert!(matches!(plan(&[]), Err(Error::Unsupported)));
        assert!(matches!(plan(&[Operation::Write(&[])]), Err(Error::Unsupported)));
        assert!(matches!(plan(&[Operation::Write(&[0; 257])]), Err(Error::Unsupported)));
        assert!(matches!(
            plan(&[Operation::Write(&[0; 5]), Operation::Read(&mut bytes)]),
            Err(Error::Unsupported)
        ));
        assert!(matches!(
            plan(&[Operation::Read(&mut bytes), Operation::Write(&[0])]),
            Err(Error::Unsupported)
        ));
    }

    #[test]
    fn maps_errors_to_embedded_hal_kinds() {
        assert_eq!(Error::Bus.kind(), ErrorKind::Bus);
        assert_eq!(Error::ArbitrationLost.kind(), ErrorKind::ArbitrationLoss);
        assert_eq!(
            Error::NoAcknowledge.kind(),
            ErrorKind::NoAcknowledge(NoAcknowledgeSource::Unknown)
        );
        assert_eq!(Error::Fifo.kind(), ErrorKind::Overrun);
        assert_eq!(Error::Timeout.kind(), ErrorKind::Other);
        assert_eq!(Error::Unsupported.kind(), ErrorKind::Other);
        assert_eq!(Error::InvalidArgument.kind(), ErrorKind::Other);
    }
}