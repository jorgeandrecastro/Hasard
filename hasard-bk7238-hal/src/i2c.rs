//! Polling I2C2 master driver for the BK7238.
//!
//! The peripheral is an SMBus-style controller: a transfer is driven
//! by writing the address byte to `DAT`, setting `SMBUS_STA`, then
//! feeding/draining one byte per `SMBUS_SI` event, clearing SI by
//! writing STA back (the SDK `i2c2.c` interrupt state machine,
//! translated to a poll loop; IRQ_I2C2 is never enabled).
//!
//! Clocking follows the SDK: peripheral clock mux selects the 26 MHz
//! XTAL for I2C2, the frequency divider uses the SDK formula
//! `round_up(round_up(26 MHz, baud) - 6, 3) - 1`, idle/SCL cranks and
//! SMBus timeout/free-detect are enabled as in `i2c2_open`.
//! Pin routing (P24/P26 second function) and clock enables are
//! explicit: see `Pin::into_i2c2_scl/sda` and [`enable_clocks`].
//!
//! Async trait methods are ready-on-first-poll wrappers around the
//! blocking transfers (busy-wait inside), matching the GD32VW553
//! HAL's cooperative fallback: a noop-waker `block_on` drives them.

use core::fmt;

use embedded_hal::i2c::{ErrorKind, ErrorType, NoAcknowledgeSource, Operation};

use crate::pac;

/// I2C2 peripheral clock (26 MHz XTAL, SDK `I2C1_DEFAULT_CLK`).
pub const I2C2_CLOCK_HZ: u32 = 26_000_000;

/// Poll budget per SI wait before giving up (`wait_si`).
const TIMEOUT_POLLS: u32 = 2_000_000;

const SI: u32 = 1 << 0;
const SCL_TIMEOUT: u32 = 1 << 1;
const INT_MODE_MASK: u32 = 0x3 << 6;
const SMBUS_ACK: u32 = 1 << 8;
const SMBUS_STOP: u32 = 1 << 9;
const SMBUS_STA: u32 = 1 << 10;
const BUSY: u32 = 1 << 15;

/// I2C bus error.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    /// A poll timed out (device absent, bus stuck).
    Timeout,
    /// Slave NACKed the address byte.
    NackAddress,
    /// Slave NACKed a data byte.
    NackData,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Error::Timeout => "i2c timeout",
            Error::NackAddress => "i2c address nack",
            Error::NackData => "i2c data nack",
        })
    }
}

impl embedded_hal::i2c::Error for Error {
    fn kind(&self) -> ErrorKind {
        match self {
            Error::Timeout => ErrorKind::Other,
            Error::NackAddress => ErrorKind::NoAcknowledge(NoAcknowledgeSource::Address),
            Error::NackData => ErrorKind::NoAcknowledge(NoAcknowledgeSource::Data),
        }
    }
}

/// Enable the I2C2 clocks in ICU: 26 MHz mux selection, power-up,
/// APB gate open (SDK `i2c2_power_up` + `i2c2_clk_source_set_26M`).
pub fn enable_clocks(icu: &pac::Icu) {
    icu.peri_clk_mux().modify(|_r, w| w.peri_clk_i2c2().set_bit());
    icu.peri_clk_pwd().modify(|_r, w| w.pwd_i2c2_clk().clear_bit());
    icu.peri_clk_gating()
        .modify(|_r, w| w.clkgate_disable_i2c2_apb().clear_bit());
}

fn round_up(a: u32, b: u32) -> u32 {
    a / b + u32::from(a % b != 0)
}

/// SDK divider formula (`I2C_CLK_DIVID`), input clock 26 MHz.
fn freq_div(baud_hz: u32) -> u16 {
    let d = round_up(round_up(I2C2_CLOCK_HZ, baud_hz) - 6, 3) - 1;
    (d & 0x3FF) as u16
}

/// I2C2 master (polling). Construct with [`I2c2::new`] after
/// [`enable_clocks`] and pin routing.
pub struct I2c2 {
    i2c: pac::I2c2,
}

impl I2c2 {
    pub fn new(i2c: pac::I2c2, baud_hz: u32) -> Self {
        i2c.sta().write(|w| unsafe { w.bits(0) });
        i2c.config().write(|w| {
            unsafe { w.i2c2_idle_cr().bits(0x3) };
            unsafe { w.i2c2_scl_cr().bits(0x4) };
            unsafe { w.i2c2_freq_div().bits(freq_div(baud_hz)) };
            unsafe { w.i2c2_smb_cs().bits(0x3) };
            w.i2c2_smb_toe().set_bit();
            w.i2c2_smb_fte().set_bit();
            w.i2c2_inh().clear_bit();
            w.i2c2_ensmb().set_bit()
        });
        Self { i2c }
    }

    fn sta_word(&self) -> u32 {
        self.i2c.sta().read().bits()
    }

    fn write_sta(&self, word: u32) {
        self.i2c.sta().write(|w| unsafe { w.bits(word & !SI) });
    }

    /// Wait for the SI event bit; recover from SCL-low timeout the
    /// SDK way (cycle ENSMB) a bounded number of times.
    fn wait_si(&self) -> Result<u32, Error> {
        for _ in 0..TIMEOUT_POLLS {
            let w = self.sta_word();
            if w & SI != 0 {
                return Ok(w);
            }
            if w & SCL_TIMEOUT != 0 {
                self.i2c.config().modify(|_r, w| w.i2c2_ensmb().clear_bit());
                self.i2c.config().modify(|_r, w| w.i2c2_ensmb().set_bit());
            }
            core::hint::spin_loop();
        }
        Err(Error::Timeout)
    }

    fn send_stop(&self, sta: u32) {
        self.write_sta((sta & !(SMBUS_STA | SMBUS_ACK)) | SMBUS_STOP);
    }

    fn wait_idle(&self) -> Result<(), Error> {
        for _ in 0..TIMEOUT_POLLS {
            if self.sta_word() & BUSY == 0 {
                return Ok(());
            }
            core::hint::spin_loop();
        }
        Err(Error::Timeout)
    }

    fn finish_stop(&self, sta: u32) -> Result<(), Error> {
        self.send_stop(sta);
        self.wait_idle()
    }

    fn int_mode_write(len: usize) -> u32 {
        match len {
            0 => 0,
            1..=3 => 1,
            4..=7 => 2,
            _ => 3,
        }
    }

    fn int_mode_read(len: usize) -> u32 {
        if len > 12 {
            0
        } else if len > 8 {
            1
        } else {
            3
        }
    }

    /// Master write of `bytes` to `addr` (7-bit), following the SDK
    /// state machine: the first byte is queued in the address-ACK
    /// event, one byte per subsequent SI event, and after the last
    /// byte's ACK event a STOP is queued and the bus is waited idle.
    /// With `repeated_start`, no STOP is sent so the caller can issue
    /// a repeated START.
    fn write_transfer(&self, addr: u8, bytes: &[u8], repeated_start: bool) -> Result<(), Error> {
        self.i2c.dat().write(|w| unsafe { w.bits(u32::from(addr << 1)) });
        let sta = self.sta_word();
        self.write_sta((sta & !INT_MODE_MASK) | (Self::int_mode_write(bytes.len()) << 6) | SMBUS_STA);
        // Address-ACK event.
        let w = self.wait_si()?;
        if w & SMBUS_STA != 0 && w & SMBUS_ACK == 0 {
            let _ = self.finish_stop(w);
            return Err(Error::NackAddress);
        }
        if bytes.is_empty() {
            if repeated_start {
                self.write_sta(w & !SMBUS_STA);
                return Ok(());
            }
            return self.finish_stop(w);
        }
        let mut idx = 0usize;
        let mut event = w;
        loop {
            if event & SMBUS_ACK == 0 {
                let _ = self.finish_stop(event);
                return Err(Error::NackData);
            }
            self.i2c.dat().write(|w| unsafe { w.bits(u32::from(bytes[idx])) });
            idx += 1;
            self.write_sta(event & !SMBUS_STA);
            event = self.wait_si()?;
            if idx == bytes.len() {
                break;
            }
        }
        if event & SMBUS_ACK == 0 {
            let _ = self.finish_stop(event);
            return Err(Error::NackData);
        }
        if repeated_start {
            self.write_sta(event & !SMBUS_STA);
            Ok(())
        } else {
            self.finish_stop(event)
        }
    }

    /// Master read of `buf.len()` bytes from `addr` (7-bit),
    /// preceded by a (repeated) START issued here.
    fn read_transfer(&self, addr: u8, buf: &mut [u8]) -> Result<(), Error> {
        self.i2c.dat().write(|w| unsafe { w.bits(u32::from((addr << 1) | 1)) });
        let sta = self.sta_word();
        self.write_sta((sta & !INT_MODE_MASK) | (Self::int_mode_read(buf.len()) << 6) | SMBUS_STA);
        // Address-ACK event.
        let mut w = self.wait_si()?;
        if w & SMBUS_STA != 0 && w & SMBUS_ACK == 0 {
            let _ = self.finish_stop(w);
            return Err(Error::NackAddress);
        }
        let mut idx = 0usize;
        loop {
            if w & SMBUS_STA != 0 {
                // Start serviced: enable ACK generation for the data
                // phase (SDK read case), clearing STA first.
                self.write_sta((w & !SMBUS_STA) | SMBUS_ACK);
                w = self.wait_si()?;
                continue;
            }
            let data_num = match w & INT_MODE_MASK {
                0x00 => 12usize,
                0x40 => 8,
                0x80 => 4,
                _ => 1,
            };
            let remaining = buf.len() - idx;
            let n = data_num.min(remaining);
            for slot in &mut buf[idx..idx + n] {
                *slot = self.i2c.dat().read().bits() as u8;
            }
            idx += n;
            let remaining = buf.len() - idx;
            if remaining == 0 {
                return self.finish_stop(w);
            }
            let mut word = (w & !SMBUS_STA) | SMBUS_ACK;
            if remaining < data_num {
                word |= INT_MODE_MASK;
            }
            self.write_sta(word);
            w = self.wait_si()?;
        }
    }

    fn transaction_blocking(&self, address: u8, operations: &mut [Operation<'_>]) -> Result<(), Error> {
        let mut i = 0;
        while i < operations.len() {
            // Collapse a Write followed by a Read into write_read
            // (repeated START); everything else runs standalone.
            let pair = matches!(operations.get(i), Some(Operation::Write(_)))
                && matches!(operations.get(i + 1), Some(Operation::Read(_)));
            if pair {
                let (head, tail) = operations.split_at_mut(i + 1);
                let Operation::Write(w) = &head[i] else { unreachable!() };
                let Operation::Read(r) = &mut tail[0] else {
                    unreachable!()
                };
                self.write_transfer(address, w, true)?;
                self.read_transfer(address, r)?;
                i += 2;
                continue;
            }
            match &mut operations[i] {
                Operation::Read(buf) => self.read_transfer(address, buf)?,
                Operation::Write(bytes) => self.write_transfer(address, bytes, false)?,
            }
            i += 1;
        }
        Ok(())
    }
}

impl ErrorType for I2c2 {
    type Error = Error;
}

impl embedded_hal::i2c::I2c for I2c2 {
    fn transaction(&mut self, address: u8, operations: &mut [Operation<'_>]) -> Result<(), Error> {
        self.transaction_blocking(address, operations)
    }
}

impl embedded_hal_async::i2c::I2c for I2c2 {
    async fn transaction(&mut self, address: u8, operations: &mut [Operation<'_>]) -> Result<(), Error> {
        self.transaction_blocking(address, operations)
    }
}
