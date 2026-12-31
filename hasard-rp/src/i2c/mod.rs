#![cfg_attr(feature = "defmt", allow(deprecated))] // Suppress warnings for defmt::Format using Error::AddressReserved

//! I2C driver.
use core::future;
use core::marker::PhantomData;
use core::mem::DropGuard;
use core::task::Poll;

pub use embedded_hal_1::i2c::Operation;
use hasard_hal_internal::{Peri, PeripheralType};
use hasard_sync::waitqueue::AtomicWaker;
use hasard_time::{Duration, Instant, Timer};
use pac::i2c;

use crate::gpio::{Flex, SIO_FUNCSEL};
use crate::interrupt::Interrupt;
use crate::interrupt::typelevel::{Binding, Interrupt as _};
use crate::mode::{Async, Blocking, Mode};
use crate::time::Hertz;
use crate::{interrupt, pac, peripherals};

/// I2C error abort reason
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum AbortReason {
    /// A bus operation was not acknowledged, e.g. due to the addressed device
    /// not being available on the bus or the device not being ready to process
    /// requests at the moment
    NoAcknowledge,
    /// The arbitration was lost, e.g. electrical problems with the clock signal
    ArbitrationLoss,
    /// Transmit ended with data still in fifo
    TxNotEmpty(u16),
    /// Other reason.
    Other(u32),
}

/// I2C error
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[non_exhaustive]
pub enum Error {
    /// I2C abort with error
    Abort(AbortReason),
    /// User passed in a read buffer that was 0 length
    InvalidReadBufferLength,
    /// User passed in a write buffer that was 0 length
    InvalidWriteBufferLength,
    /// Target i2c address is out of range
    AddressOutOfRange(u16),
    /// SDA is being held low
    SDAHeldLow,
    /// SCL is being held low
    SCLHeldLow,
    /// Target i2c address is reserved
    #[deprecated = "embassy_rp no longer prevents accesses to reserved addresses."]
    AddressReserved(u16),
    /// Operation timed out
    Timeout,
}

/// I2C Config error
#[derive(Debug, PartialEq, Eq, Copy, Clone)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[non_exhaustive]
pub enum ConfigError {
    /// Max i2c speed is 1MHz
    FrequencyTooHigh,
    /// The sys clock is too slow to support given frequency
    ClockTooSlow,
    /// The sys clock is too fast to support given frequency
    ClockTooFast,
}

/// I2C target address.
///
/// Use [`Address::SevenBit`] for the usual 7-bit addressing, and [`Address::TenBit`] for
/// devices using the 10-bit addressing extension. A bare `u8` converts to a 7-bit address,
/// a bare `u16` to a 10-bit one.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Address {
    /// 7-bit address.
    SevenBit(u8),
    /// 10-bit address.
    TenBit(u16),
}

impl Address {
    fn is_ten_bit(self) -> bool {
        matches!(self, Self::TenBit(_))
    }

    fn value(self) -> u16 {
        match self {
            Self::SevenBit(a) => a as u16,
            Self::TenBit(a) => a,
        }
    }

    fn check(self) -> Result<(), Error> {
        let max = match self {
            Self::SevenBit(_) => 0x7f,
            Self::TenBit(_) => 0x3ff,
        };
        if self.value() > max {
            return Err(Error::AddressOutOfRange(self.value()));
        }
        Ok(())
    }
}

impl From<u8> for Address {
    fn from(addr: u8) -> Self {
        Self::SevenBit(addr)
    }
}

impl From<u16> for Address {
    fn from(addr: u16) -> Self {
        Self::TenBit(addr)
    }
}

/// I2C config.
#[non_exhaustive]
#[derive(Copy, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct Config {
    /// Frequency.
    pub frequency: Hertz,
    /// Enable internal pullup on SDA.
    ///
    /// Using external pullup resistors is recommended for I2C. If you do
    /// have external pullups you should not enable this.
    pub sda_pullup: bool,
    /// Enable internal pullup on SCL.
    ///
    /// Using external pullup resistors is recommended for I2C. If you do
    /// have external pullups you should not enable this.
    pub scl_pullup: bool,
    /// Timeout for I2C operations.
    pub timeout: Duration,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            frequency: Hertz(100_000),
            sda_pullup: true,
            scl_pullup: true,
            timeout: Duration::from_millis(1000),
        }
    }
}
/// Reject empty operations up front: one partway through would leave the bus held with no STOP.
fn check_operations(operations: &[Operation<'_>]) -> Result<(), Error> {
    check_lens(operations.iter().map(|op| match op {
        Operation::Read(buf) => (true, buf.len()),
        Operation::Write(buf) => (false, buf.len()),
    }))
}

fn check_lens(lens: impl Iterator<Item = (bool, usize)>) -> Result<(), Error> {
    for (is_read, len) in lens {
        if len == 0 {
            return Err(if is_read {
                Error::InvalidReadBufferLength
            } else {
                Error::InvalidWriteBufferLength
            });
        }
    }
    Ok(())
}

#[derive(Copy, Clone)]
struct Timeout {
    deadline: Instant,
}

impl Timeout {
    #[inline]
    fn new(duration: Duration) -> Self {
        Self {
            deadline: Instant::now() + duration,
        }
    }

    #[inline]
    fn expired(self) -> bool {
        Instant::now() > self.deadline
    }
}

/// Size of I2C FIFO.
pub const FIFO_SIZE: u8 = 16;

mod asynch;
mod blocking;
mod instance;
pub mod slave;
mod traits;

pub(crate) use instance::Info;
pub use instance::{Instance, SclPin, SdaPin};

/// I2C driver.
pub struct I2c<'d, M: Mode> {
    info: &'static Info,
    phantom: PhantomData<(&'d mut (), M)>,
    sda: Flex<'d>,
    scl: Flex<'d>,
    timeout: Duration,
}

impl<M: Mode> core::fmt::Debug for I2c<'_, M> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("I2c")
            .field("phantom", &self.phantom)
            .finish_non_exhaustive()
    }
}

/// Interrupt handler.
pub struct InterruptHandler<T: Instance> {
    _uart: PhantomData<T>,
}

impl<T: Instance> interrupt::typelevel::Handler<T::Interrupt> for InterruptHandler<T> {
    // Mask interrupts and wake any task waiting for this interrupt
    unsafe fn on_interrupt() {
        let info = T::info();
        let i2c = info.regs;
        i2c.ic_intr_mask().write_value(pac::i2c::regs::IcIntrMask::default());

        info.waker.wake();
    }
}

/// I2C function select.
pub(super) const I2C_FUNCSEL: u8 = 3;

pub(crate) fn set_up_i2c_pin(pin: &mut Flex<'_>, pullup: bool) {
    pin.write_pad(|w| {
        w.set_schmitt(true);
        w.set_slewfast(false);
        w.set_ie(true);
        w.set_od(false);
        w.set_pue(pullup);
        w.set_pde(false);
    });
    pin.set_function(I2C_FUNCSEL);
}
