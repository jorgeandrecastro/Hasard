//! I2C master driver for the ESP32-C3 (controller `I2C0`).
//!
//! The driver is **async-first**: all bus logic lives in a single `async`
//! state machine, and both [`embedded_hal_async::i2c::I2c`] (non-blocking) and
//! [`embedded_hal_1::i2c::I2c`] (blocking, for synchronous drivers) are
//! implemented on top of it.
//!
//! It is a general-purpose peripheral driver: it knows nothing about any
//! particular device. Any `embedded-hal` / `embedded-hal-async` I2C driver can
//! use it.
//!
//! # Example
//!
//! ```rust,ignore
//! use embedded_hal_async::i2c::I2c as _;
//! use hazard3_esp32_c3_hal::i2c::{Config, I2c0};
//!
//! // new(scl, sda, config): SCL on GPIO5, SDA on GPIO4, 100 kHz.
//! let mut i2c = I2c0::new(5, 4, Config::default())?;
//!
//! // Async: other tasks keep running during the transfer.
//! let mut chip_id = [0u8; 1];
//! i2c.write_read(0x76, &[0xD0], &mut chip_id).await?;
//! ```
//!
//! Synchronous drivers use the same type through the blocking
//! [`embedded_hal_1::i2c::I2c`] trait.
//!
//! # Cargo features
//!
//! - `i2c-irq`: interrupt-driven async transfers on `I2C_EXT0` (pulls in
//!   `esp-hal` for the interrupt binding). Without it, the async
//!   implementation uses cooperative polling.
//!
//! # How it works
//!
//! A transaction is split into *segments*. Each segment is one run of the
//! controller's command list (at most 8 commands) that ends with either:
//!
//! - `STOP` — end of the transaction, completion is signalled by
//!   `trans_complete`;
//! - `END` — the controller pauses so the 32-byte FIFO can be refilled or
//!   drained, completion is signalled by `end_detect`.
//!
//! Adjacent operations of the same direction are merged (no repeated START),
//! a direction change produces a repeated START, and a single STOP is issued
//! at the very end, as required by the `embedded-hal` contract.
//!
//! # Async behaviour
//!
//! With the `i2c-irq` feature the async implementation is **interrupt-driven**:
//! the task arms the `I2C_EXT0` interrupt, starts the hardware run and
//! returns `Poll::Pending`. The interrupt handler only records the event,
//! masks the interrupt and wakes the task; no busy-waiting is involved and the
//! CPU can sleep. The FIFO is only touched by the task that owns the
//! transaction, while the interrupt is masked, so there is no concurrent FIFO
//! access. Hardware bus timeout (`time_out`) and NACK / arbitration-loss
//! events are reported through the same path.
//!
//! Without the `i2c-irq` feature the async implementation falls back to
//! cooperative polling: the task yields to the executor on every poll. The
//! timeout is then expressed in polls (see [`I2c0::with_timeout_polls`]).
//!
//! The blocking [`embedded_hal_1::i2c::I2c`] implementation never uses
//! interrupts: it spins on the status registers, so it also works with
//! interrupts disabled.
//!
//! # Error recovery and cancellation
//!
//! After any error (NACK, arbitration loss, timeout) the controller is fully
//! reset and reconfigured, exactly as in [`I2c0::new`], so the next
//! transaction works as soon as the device is back on the bus. The same
//! recovery runs at the start of a transaction if the previous future was
//! dropped mid-flight.
//!
//! # Wiring
//!
//! SDA and SCL need pull-up resistors (typically 2.2 kΩ – 4.7 kΩ). The
//! internal pull-ups are enabled as a fallback but are too weak for reliable
//! operation at higher speeds. Avoid GPIO18 and GPIO19 if you use the
//! built-in USB-Serial-JTAG.

use core::fmt;
use core::future::{poll_fn, Future};
use core::hint::spin_loop;
use core::pin::pin;
use core::task::{Context, Poll, Waker};

use embedded_hal_1::i2c::{ErrorKind, ErrorType, I2c, NoAcknowledgeSource, Operation};
use embedded_hal_async::i2c::I2c as AsyncI2c;

use crate::pac;

/// Source clock of the controller (XTAL).
const SCLK_HZ: u32 = 40_000_000;
/// Size of the hardware TX and RX FIFOs.
const FIFO_LEN: usize = 32;
/// Maximum number of hardware commands per run.
const MAX_CMDS: usize = 8;
/// Highest usable GPIO number on the ESP32-C3 (0..=21).
const MAX_PIN: u8 = 21;
/// GPIO matrix signal indices of I2CEXT0 (same index for input and output).
const SIG_SCL: u8 = 53;
const SIG_SDA: u8 = 54;
/// Default timeout, in status polls (see [`I2c0::with_timeout_polls`]).
const DEFAULT_TIMEOUT_POLLS: u32 = 2_000_000;
/// Interrupt bits used by the driver.
const INT_END_DETECT: u32 = 1 << 3;
const INT_ARBITRATION_LOST: u32 = 1 << 5;
const INT_TRANS_COMPLETE: u32 = 1 << 7;
const INT_TIME_OUT: u32 = 1 << 8;
const INT_NACK: u32 = 1 << 10;
/// Hardware bus timeout: SCL stuck for 2^value source-clock cycles.
const HW_TIMEOUT_EXP: u8 = 22;
/// Mask of all I2C interrupt bits (bits 0..=17).
const INT_ALL: u32 = 0x3_ffff;

/// I2C configuration.
///
/// The default is a 100 kHz bus (standard mode). Use 400 kHz for fast mode.
///
/// ```rust,ignore
/// let fast = Config { frequency: 400_000 };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Config {
    /// SCL frequency in Hz (1 kHz ..= 400 kHz).
    pub frequency: u32,
}

/// Standard mode: 100 kHz.
impl Default for Config {
    fn default() -> Self {
        Self { frequency: 100_000 }
    }
}

/// I2C errors.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    /// Generic bus error.
    Bus,
    /// Arbitration was lost to another master.
    Arbitration,
    /// The address or a data byte was not acknowledged.
    Acknowledge,
    /// The controller did not finish in time (e.g. SCL held low).
    Timeout,
    /// Invalid pin, frequency, address or configuration.
    InvalidArgument,
}

/// Human-readable error messages.
impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Error::Bus => "bus error",
            Error::Arbitration => "arbitration lost",
            Error::Acknowledge => "no acknowledge",
            Error::Timeout => "timeout",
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
/// | `Arbitration` | `ArbitrationLoss` |
/// | `Acknowledge` | `NoAcknowledge(Unknown)` |
/// | `Timeout`, `InvalidArgument` | `Other` |
///
/// The controller cannot tell whether the address or a data byte was NACKed,
/// hence `NoAcknowledgeSource::Unknown`.
impl embedded_hal_1::i2c::Error for Error {
    fn kind(&self) -> ErrorKind {
        match self {
            Error::Bus => ErrorKind::Bus,
            Error::Arbitration => ErrorKind::ArbitrationLoss,
            Error::Acknowledge => ErrorKind::NoAcknowledge(NoAcknowledgeSource::Unknown),
            Error::Timeout | Error::InvalidArgument => ErrorKind::Other,
        }
    }
}

/// One entry of the hardware command list.
#[derive(Clone, Copy)]
enum Cmd {
    /// (Repeated) START condition.
    Start,
    /// Write `n` bytes from the TX FIFO, checking the ACK.
    Write(u8),
    /// Read `len` bytes into the RX FIFO; `nack` selects NACK instead of ACK.
    Read { len: u8, nack: bool },
    /// STOP condition: ends the transaction (`trans_complete`).
    Stop,
    /// Pause the command list so the FIFO can be reloaded (`end_detect`).
    End,
}

/// Bus timing parameters for a given frequency.
struct Timing {
    /// Source clock divider (1-based).
    div: u32,
    /// SCL low period, in divided-clock cycles.
    scl_low: u32,
    /// SCL high period (including `scl_wait_high`).
    scl_high: u32,
    /// Extra wait after SCL is released, for clock stretching.
    scl_wait_high: u32,
    /// SDA hold time after the SCL falling edge.
    sda_hold: u32,
    /// SDA sampling point.
    sda_sample: u32,
    /// START / STOP setup time.
    setup: u32,
    /// START / STOP hold time.
    hold: u32,
}

impl Timing {
    /// Same computation as the ESP-IDF driver for the C3 controller.
    fn compute(freq: u32) -> Self {
        let div = SCLK_HZ / (freq * 1024) + 1;
        let sclk = SCLK_HZ / div;
        let half = sclk / freq / 2;
        let scl_wait_high = if freq >= 80_000 { half / 2 - 2 } else { half / 4 };
        Self {
            div,
            scl_low: half,
            scl_high: half - scl_wait_high,
            scl_wait_high,
            sda_hold: half / 2,
            sda_sample: half / 2 - 1,
            setup: half,
            hold: half,
        }
    }
}

/// Returns `(is_read, length)` for an operation.
#[inline]
fn op_info(op: &Operation<'_>) -> (bool, usize) {
    match op {
        Operation::Read(b) => (true, b.len()),
        Operation::Write(b) => (false, b.len()),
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

/// I2C master on the `I2C0` controller.
///
/// Implements [`embedded_hal_async::i2c::I2c`] and [`embedded_hal_1::i2c::I2c`].
/// All operations take `&mut self`: to share the bus between several tasks,
/// wrap it in an async lock.
pub struct I2c0 {
    timeout_polls: u32,
    /// Use the interrupt-driven wait (set per transaction, async only).
    irq: bool,
    /// A transaction is in flight (set while `run` is executing).
    /// Still set at the start of the next one if the previous future was dropped.
    in_flight: bool,
    config: Config,
    scl: u8,
    sda: u8,
}

impl I2c0 {
    /// Creates and configures the I2C master on the given GPIO pins.
    ///
    /// `scl` comes first, then `sda`. Both are GPIO numbers (0..=21).
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidArgument`] if a pin is out of range, if both
    /// pins are identical, or if the frequency is outside 1 kHz ..= 400 kHz.
    ///
    /// # Notes
    ///
    /// - Only one `I2c0` should exist at a time: `new` takes over the `I2C0`
    ///   controller, and the `SYSTEM`, `IO_MUX` and `GPIO` registers it needs.
    /// - With the `i2c-irq` feature, `new` also binds the `I2C_EXT0` interrupt
    ///   handler. All interrupt sources stay masked until a transfer starts.
    /// - The bus needs external pull-up resistors (see the module docs).
    ///
    /// ```rust,ignore
    /// let i2c = I2c0::new(5, 4, Config::default())?; // SCL = GPIO5, SDA = GPIO4
    /// ```
    pub fn new(scl: u8, sda: u8, config: Config) -> Result<Self, Error> {
        if scl > MAX_PIN
            || sda > MAX_PIN
            || scl == sda
            || !(1_000..=400_000).contains(&config.frequency)
        {
            return Err(Error::InvalidArgument);
        }

        Self::hw_init(scl, sda, config);

        #[cfg(feature = "i2c-irq")]
        irq::bind();

        Ok(Self {
            timeout_polls: DEFAULT_TIMEOUT_POLLS,
            irq: false,
            in_flight: false,
            config,
            scl,
            sda,
        })
    }

    /// Sets the maximum number of status polls per hardware run before
    /// [`Error::Timeout`] is returned (minimum 1).
    ///
    /// In blocking mode one poll is one tight-loop iteration; in async mode
    /// one poll is one executor turn. Increase it for very low frequencies.
    ///
    /// This only applies to blocking transfers and to async transfers
    /// without the `i2c-irq` feature: interrupt-driven transfers rely on the
    /// hardware bus timeout instead.
    ///
    /// ```rust,ignore
    /// let i2c = I2c0::new(5, 4, Config::default())?.with_timeout_polls(5_000_000);
    /// ```
    #[must_use]
    pub fn with_timeout_polls(mut self, polls: u32) -> Self {
        self.timeout_polls = polls.max(1);
        self
    }

    /// Full (re)initialisation of the controller: peripheral reset, clock,
    /// bus timing, filters and pin routing. Used by [`I2c0::new`] and by error
    /// recovery. A peripheral reset is the only way to bring the controller
    /// back from a failed transfer: `fsm_rst` only resets the SCL state machine.
    fn hw_init(scl: u8, sda: u8, config: Config) {
        // Peripheral clock and reset.
        let system = unsafe { pac::SYSTEM::steal() };
        system.perip_clk_en0().modify(|_, w| w.i2c_ext0_clk_en().set_bit());
        system.perip_rst_en0().modify(|_, w| w.i2c_ext0_rst().set_bit());
        system.perip_rst_en0().modify(|_, w| w.i2c_ext0_rst().clear_bit());

        let i2c = Self::regs();
        i2c.ctr().write(|w| {
            w.sda_force_out().open_drain();
            w.scl_force_out().open_drain();
            w.ms_mode().set_bit();
            w.arbitration_en().set_bit();
            w.clk_en().set_bit();
            w
        });
        i2c.fifo_conf().modify(|_, w| w.nonfifo_en().clear_bit());

        // Clock and bus timing.
        let t = Timing::compute(config.frequency);
        i2c.clk_conf().write(|w| unsafe {
            w.sclk_sel().clear_bit(); // XTAL, 40 MHz
            w.sclk_div_num().bits((t.div - 1) as u8);
            w.sclk_active().set_bit();
            w
        });
        i2c.scl_low_period()
            .write(|w| unsafe { w.scl_low_period().bits((t.scl_low - 1) as u16) });
        i2c.scl_high_period().write(|w| unsafe {
            w.scl_high_period().bits(t.scl_high as u16);
            w.scl_wait_high_period().bits(t.scl_wait_high as u8);
            w
        });
        i2c.sda_hold().write(|w| unsafe { w.time().bits(t.sda_hold as u16) });
        i2c.sda_sample().write(|w| unsafe { w.time().bits(t.sda_sample as u16) });
        i2c.scl_start_hold().write(|w| unsafe { w.time().bits((t.hold - 1) as u16) });
        i2c.scl_rstart_setup().write(|w| unsafe { w.time().bits(t.setup as u16) });
        i2c.scl_stop_setup().write(|w| unsafe { w.time().bits(t.setup as u16) });
        i2c.scl_stop_hold().write(|w| unsafe { w.time().bits(t.hold as u16) });

        i2c.filter_cfg().write(|w| unsafe {
            w.scl_filter_en().set_bit();
            w.sda_filter_en().set_bit();
            w.scl_filter_thres().bits(7);
            w.sda_filter_thres().bits(7);
            w
        });

        // Hardware bus timeout (SCL stuck low), reported by the `time_out` interrupt.
        i2c.to().write(|w| unsafe {
            w.time_out_value().bits(HW_TIMEOUT_EXP);
            w.time_out_en().set_bit();
            w
        });

        // Latch the configuration (clock + timings). Required on the C3.
        i2c.ctr().modify(|_, w| w.conf_upgate().set_bit());

        // Pads: IO_MUX function 1 (GPIO matrix), internal pull-up as fallback.
        let io_mux = unsafe { pac::IO_MUX::steal() };
        for pin in [scl, sda] {
            io_mux.gpio(pin as usize).modify(|_, w| unsafe {
                w.fun_ie().set_bit();
                w.fun_wpu().set_bit();
                w.mcu_sel().bits(1);
                w
            });
        }

        // GPIO matrix routing: I2CEXT0_SCL = 53, I2CEXT0_SDA = 54.
        let gpio = unsafe { pac::GPIO::steal() };
        gpio.func_in_sel_cfg(SIG_SCL as usize).write(|w| unsafe {
            w.in_sel().bits(scl);
            w.sel().set_bit();
            w
        });
        gpio.func_in_sel_cfg(SIG_SDA as usize).write(|w| unsafe {
            w.in_sel().bits(sda);
            w.sel().set_bit();
            w
        });
        gpio.func_out_sel_cfg(scl as usize).write(|w| unsafe {
            w.out_sel().bits(SIG_SCL);
            w.oen_sel().clear_bit(); // output enable driven by the peripheral
            w
        });
        gpio.func_out_sel_cfg(sda as usize).write(|w| unsafe {
            w.out_sel().bits(SIG_SDA);
            w.oen_sel().clear_bit();
            w
        });
    }

    /// Brings the controller back to a pristine state after an error or after
    /// a cancelled transaction.
    fn recover(&mut self) {
        Self::hw_init(self.scl, self.sda, self.config);
    }

    #[inline(always)]
    fn regs() -> pac::I2C0 {
        unsafe { pac::I2C0::steal() }
    }

    fn flush_fifos(i2c: &pac::I2C0) {
        i2c.fifo_conf().modify(|_, w| {
            w.tx_fifo_rst().set_bit();
            w.rx_fifo_rst().set_bit();
            w
        });
        i2c.fifo_conf().modify(|_, w| {
            w.tx_fifo_rst().clear_bit();
            w.rx_fifo_rst().clear_bit();
            w
        });
    }

    /// Resets the state machine, the FIFOs and all pending interrupts.
    ///
    /// Called at the start of every transaction and after every error, so a
    /// cancelled or failed transfer never affects the next one.
    fn reset_state(&mut self) {
        let i2c = Self::regs();
        i2c.ctr().modify(|_, w| w.fsm_rst().set_bit());
        i2c.ctr().modify(|_, w| w.fsm_rst().clear_bit());
        Self::flush_fifos(&i2c);
        i2c.int_ena().write(|w| unsafe { w.bits(0) });
        i2c.int_clr().write(|w| unsafe { w.bits(INT_ALL) });
        i2c.ctr().modify(|_, w| w.conf_upgate().set_bit());
    }

    #[inline(always)]
    fn push(i2c: &pac::I2C0, byte: u8) {
        i2c.data().write(|w| unsafe { w.fifo_rdata().bits(byte) });
    }

    #[inline(always)]
    fn pop(i2c: &pac::I2C0) -> u8 {
        i2c.data().read().fifo_rdata().bits()
    }

    fn program(i2c: &pac::I2C0, cmds: &[Cmd]) {
        debug_assert!(cmds.len() <= MAX_CMDS);
        for (idx, cmd) in cmds.iter().enumerate() {
            match *cmd {
                Cmd::Start => i2c.comd(idx).write(|w| w.opcode().rstart()),
                Cmd::Write(n) => i2c.comd(idx).write(|w| unsafe {
                    w.byte_num().bits(n);
                    w.ack_check_en().set_bit();
                    w.opcode().write();
                    w
                }),
                Cmd::Read { len, nack } => i2c.comd(idx).write(|w| unsafe {
                    w.byte_num().bits(len);
                    w.ack_check_en().clear_bit();
                    w.ack_value().bit(nack); // 0 = ACK, 1 = NACK
                    w.opcode().read();
                    w
                }),
                Cmd::Stop => i2c.comd(idx).write(|w| w.opcode().stop()),
                Cmd::End => i2c.comd(idx).write(|w| w.opcode().end()),
            };
        }
    }

    #[inline]
    fn start(i2c: &pac::I2C0) {
        i2c.ctr().modify(|_, w| w.trans_start().set_bit());
    }

    /// Arms the interrupt (async mode) and starts the programmed run.
    #[inline]
    fn launch(&self, i2c: &pac::I2C0, stop: bool) {
        #[cfg(feature = "i2c-irq")]
        if self.irq {
            irq::arm(i2c, stop);
        }
        #[cfg(not(feature = "i2c-irq"))]
        let _ = (self, stop);
        Self::start(i2c);
    }

    /// Checks the controller status once. Errors are tested before completion.
    fn poll_status(i2c: &pac::I2C0, stop: bool) -> Option<Result<(), Error>> {
        let raw = i2c.int_raw().read();
        if raw.nack().bit_is_set() {
            return Some(Err(Error::Acknowledge));
        }
        if raw.arbitration_lost().bit_is_set() {
            return Some(Err(Error::Arbitration));
        }
        if raw.time_out().bit_is_set() {
            return Some(Err(Error::Timeout));
        }
        let finished = if stop {
            raw.trans_complete().bit_is_set()
        } else {
            raw.end_detect().bit_is_set()
        };
        if finished {
            i2c.int_clr().write(|w| {
                w.trans_complete().clear_bit_by_one();
                w.end_detect().clear_bit_by_one();
                w
            });
            return Some(Ok(()));
        }
        None
    }

    /// Waits for the end of a hardware run: `trans_complete` if it ends with
    /// `STOP`, `end_detect` if it ends with `END`.
    async fn wait(&mut self, stop: bool) -> Result<(), Error> {
        #[cfg(feature = "i2c-irq")]
        if self.irq {
            let result = irq::IrqWait::new(stop).await;
            if result.is_err() {
                self.recover();
            }
            return result;
        }
        self.wait_poll(stop).await
    }

    /// Polling wait: spins in blocking mode, yields to the executor in async mode.
    async fn wait_poll(&mut self, stop: bool) -> Result<(), Error> {
        let i2c = Self::regs();
        let mut polls = self.timeout_polls;
        let result = poll_fn(|cx| match Self::poll_status(&i2c, stop) {
            Some(r) => Poll::Ready(r),
            None => {
                if polls == 0 {
                    return Poll::Ready(Err(Error::Timeout));
                }
                polls -= 1;
                cx.waker().wake_by_ref();
                Poll::Pending
            }
        })
        .await;
        if result.is_err() {
            self.recover();
        }
        result
    }

    /// Writes `data`.
    ///
    /// `start`: emit a (repeated) START and the address first.
    /// `stop`: emit a STOP at the end.
    /// An empty `data` with `start` only sends the address (presence probe).
    async fn write_segment(
        &mut self,
        address: u8,
        data: &[u8],
        start: bool,
        stop: bool,
    ) -> Result<(), Error> {
        let i2c = Self::regs();
        let mut rest = data;
        let mut first = start;

        loop {
            // The TX FIFO holds the address byte (first chunk only) plus data.
            let cap = if first { FIFO_LEN - 1 } else { FIFO_LEN };
            let n = rest.len().min(cap);
            let (chunk, tail) = rest.split_at(n);
            let last = tail.is_empty();

            let mut cmds = [Cmd::End; MAX_CMDS];
            let mut k = 0;
            if first {
                cmds[k] = Cmd::Start;
                cmds[k + 1] = Cmd::Write((n + 1) as u8);
                k += 2;
                Self::push(&i2c, address << 1);
            } else {
                cmds[k] = Cmd::Write(n as u8);
                k += 1;
            }
            for &b in chunk {
                Self::push(&i2c, b);
            }
            let stop_now = last && stop;
            cmds[k] = if stop_now { Cmd::Stop } else { Cmd::End };
            k += 1;

            Self::program(&i2c, &cmds[..k]);
            self.launch(&i2c, stop_now);
            self.wait(stop_now).await?;

            if last {
                return Ok(());
            }
            rest = tail;
            first = false;
        }
    }

    /// Reads into `buf`.
    ///
    /// `nack_last`: send a NACK after the last byte (end of a read series);
    /// otherwise the last byte is ACKed because another read follows.
    async fn read_segment(
        &mut self,
        address: u8,
        buf: &mut [u8],
        start: bool,
        nack_last: bool,
        stop: bool,
    ) -> Result<(), Error> {
        let i2c = Self::regs();
        let total = buf.len();
        let mut done = 0;
        let mut first = start;

        while done < total {
            let n = (total - done).min(FIFO_LEN);
            let last = done + n == total;

            let mut cmds = [Cmd::End; MAX_CMDS];
            let mut k = 0;
            if first {
                cmds[k] = Cmd::Start;
                cmds[k + 1] = Cmd::Write(1);
                k += 2;
                Self::push(&i2c, (address << 1) | 1);
            }
            if last && nack_last {
                // ACK the first n-1 bytes, NACK the last one.
                if n > 1 {
                    cmds[k] = Cmd::Read { len: (n - 1) as u8, nack: false };
                    k += 1;
                }
                cmds[k] = Cmd::Read { len: 1, nack: true };
                k += 1;
            } else {
                cmds[k] = Cmd::Read { len: n as u8, nack: false };
                k += 1;
            }
            let stop_now = last && stop;
            cmds[k] = if stop_now { Cmd::Stop } else { Cmd::End };
            k += 1;

            Self::program(&i2c, &cmds[..k]);
            self.launch(&i2c, stop_now);
            self.wait(stop_now).await?;

            for b in &mut buf[done..done + n] {
                *b = Self::pop(&i2c);
            }
            done += n;
            first = false;
        }
        Ok(())
    }

    /// Runs an `embedded-hal` transaction.
    ///
    /// Adjacent operations of the same direction are merged, a direction
    /// change produces a repeated START, and one STOP ends the transaction.
    /// Empty operations are skipped; a transaction made only of empty writes
    /// is an address probe.
    async fn run(
        &mut self,
        address: u8,
        ops: &mut [Operation<'_>],
        irq: bool,
    ) -> Result<(), Error> {
        if address > 0x7f {
            return Err(Error::InvalidArgument);
        }
        self.irq = irq && cfg!(feature = "i2c-irq");
        if self.in_flight {
            // The previous transaction future was dropped mid-flight.
            self.recover();
        } else {
            self.reset_state();
        }
        self.in_flight = true;
        let result = self.run_ops(address, ops).await;
        self.in_flight = false;
        result
    }

    async fn run_ops(&mut self, address: u8, ops: &mut [Operation<'_>]) -> Result<(), Error> {
        let total: usize = ops.iter().map(|op| op_info(op).1).sum();
        if total == 0 {
            if ops.iter().any(|op| matches!(op, Operation::Write(_))) {
                return self.write_segment(address, &[], true, true).await;
            }
            return Ok(());
        }

        let mut prev: Option<bool> = None; // Some(true) = previous op was a read
        for i in 0..ops.len() {
            let (is_read, len) = op_info(&ops[i]);
            if len == 0 {
                continue;
            }
            let start = prev != Some(is_read);

            // Next non-empty operation decides STOP and the final ACK/NACK.
            let mut next: Option<bool> = None;
            for op in &ops[i + 1..] {
                let (r, l) = op_info(op);
                if l > 0 {
                    next = Some(r);
                    break;
                }
            }
            let stop = next.is_none();

            match &mut ops[i] {
                Operation::Write(data) => {
                    self.write_segment(address, &**data, start, stop).await?
                }
                Operation::Read(buf) => {
                    let nack_last = next != Some(true);
                    self.read_segment(address, &mut **buf, start, nack_last, stop)
                        .await?
                }
            }
            prev = Some(is_read);
        }
        Ok(())
    }
}

impl ErrorType for I2c0 {
    type Error = Error;
}

/// Blocking implementation, for synchronous `embedded-hal` drivers.
///
/// It runs the same state machine as the async implementation, spinning on
/// the status registers instead of using interrupts, so it also works with
/// interrupts disabled.
///
/// Only `transaction` is implemented; `read`, `write` and `write_read` come
/// from the trait's default methods.
impl I2c for I2c0 {
    fn transaction(
        &mut self,
        address: u8,
        operations: &mut [Operation<'_>],
    ) -> Result<(), Error> {
        block_on(self.run(address, operations, false))
    }
}

/// Non-blocking implementation: other tasks run while a transfer is in flight.
///
/// Interrupt-driven with the `i2c-irq` feature, cooperative polling otherwise.
///
/// # Cancel safety
///
/// Dropping a transaction future before it completes is safe: the next
/// transaction fully resets the controller before it starts.
impl AsyncI2c for I2c0 {
    async fn transaction(
        &mut self,
        address: u8,
        operations: &mut [Operation<'_>],
    ) -> Result<(), Error> {
        self.run(address, operations, true).await
    }
}

/// Interrupt-driven completion (feature `i2c-irq`).
///
/// The handler records the interrupt bits, masks the interrupt and wakes the
/// waiting task. The task then decodes the event and, if needed, programs the
/// next hardware run. The FIFO is never touched from the handler.
#[cfg(feature = "i2c-irq")]
mod irq {
    use super::*;
    use core::cell::RefCell;
    use core::pin::Pin;
    use critical_section::Mutex;

    /// State shared between the interrupt handler and the transaction future.
    struct IrqState {
        /// Interrupt bits seen by the handler since the last `arm()`.
        event: u32,
        waker: Option<Waker>,
    }

    static STATE: Mutex<RefCell<IrqState>> =
        Mutex::new(RefCell::new(IrqState { event: 0, waker: None }));

    /// Binds the `I2C_EXT0` handler. All I2C interrupt sources stay masked
    /// until a transaction arms them.
    pub(super) fn bind() {
        esp_hal::interrupt::bind_handler(
            esp_hal::peripherals::Interrupt::I2C_EXT0,
            esp_hal::interrupt::InterruptHandler::new(
                i2c0_interrupt_handler,
                esp_hal::interrupt::Priority::Priority1,
            ),
        );
    }

    /// Enables the interrupts needed for one hardware run.
    pub(super) fn arm(i2c: &pac::I2C0, stop: bool) {
        critical_section::with(|cs| STATE.borrow_ref_mut(cs).event = 0);
        let done = if stop { INT_TRANS_COMPLETE } else { INT_END_DETECT };
        i2c.int_clr().write(|w| unsafe { w.bits(INT_ALL) });
        i2c.int_ena().write(|w| unsafe {
            w.bits(done | INT_NACK | INT_ARBITRATION_LOST | INT_TIME_OUT)
        });
    }

    /// `I2C_EXT0` interrupt handler.
    extern "C" fn i2c0_interrupt_handler() {
        let i2c = I2c0::regs();
        let st = i2c.int_st().read().bits();
        if st == 0 {
            return;
        }
        // Acknowledge what we saw and mask everything: the task re-arms for
        // the next run. No FIFO access here.
        i2c.int_clr().write(|w| unsafe { w.bits(st) });
        i2c.int_ena().write(|w| unsafe { w.bits(0) });
        critical_section::with(|cs| {
            let mut state = STATE.borrow_ref_mut(cs);
            state.event |= st;
            if let Some(waker) = state.waker.take() {
                waker.wake();
            }
        });
    }

    /// Future that completes when the armed hardware run finishes or fails.
    pub(super) struct IrqWait {
        stop: bool,
    }

    impl IrqWait {
        pub(super) fn new(stop: bool) -> Self {
            Self { stop }
        }
    }

    impl Future for IrqWait {
        type Output = Result<(), Error>;

        fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
            let done = if self.stop { INT_TRANS_COMPLETE } else { INT_END_DETECT };
            critical_section::with(|cs| {
                let mut state = STATE.borrow_ref_mut(cs);
                // Errors take priority over completion.
                let result = if state.event & INT_NACK != 0 {
                    Some(Err(Error::Acknowledge))
                } else if state.event & INT_ARBITRATION_LOST != 0 {
                    Some(Err(Error::Arbitration))
                } else if state.event & INT_TIME_OUT != 0 {
                    Some(Err(Error::Timeout))
                } else if state.event & done != 0 {
                    Some(Ok(()))
                } else {
                    None
                };
                match result {
                    Some(r) => {
                        state.event = 0;
                        state.waker = None;
                        Poll::Ready(r)
                    }
                    None => {
                        // Registered inside the critical section: the handler
                        // cannot fire between the check and the registration.
                        match &state.waker {
                            Some(w) if w.will_wake(cx.waker()) => {}
                            _ => state.waker = Some(cx.waker().clone()),
                        }
                        Poll::Pending
                    }
                }
            })
        }
    }

    impl Drop for IrqWait {
        /// Cancellation: mask the interrupt so a late event cannot fire.
        fn drop(&mut self) {
            I2c0::regs().int_ena().write(|w| unsafe { w.bits(0) });
            critical_section::with(|cs| STATE.borrow_ref_mut(cs).waker = None);
        }
    }
}