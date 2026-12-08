//! BL616 I2C0 master, using cooperative polling rather than interrupts.
//!
//! This initial driver uses GPIO14 for SCL and GPIO11 for SDA, as in the
//! BL616DK SDK. It requires external pull-ups and a running XCLK of known
//! frequency. Both I2C controllers share the clock configured here.
//!
//! The controller supports packets of 1..=256 bytes and a repeated-start
//! read preceded by at most four write bytes. Unsupported transaction shapes,
//! including address-only transfers, are rejected before touching the bus.

use core::future::{Future, poll_fn};
use core::pin::pin;
use core::task::{Context, Poll, Waker};

use embedded_hal::i2c::{ErrorKind, ErrorType, NoAcknowledgeSource, Operation};

use crate::pac;

const TIMEOUT_POLLS: u32 = 2_000_000;

/// I2C configuration and transfer errors.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    /// XCLK or the requested standard-mode frequency cannot be represented.
    InvalidFrequency,
    /// A seven-bit address was outside the supported range.
    InvalidAddress,
    /// The controller cannot represent this transaction without an extra STOP.
    Unsupported,
    /// The target did not acknowledge an address or data byte.
    NoAcknowledge,
    /// Another master won arbitration.
    ArbitrationLost,
    /// The hardware FIFO reported an error.
    Fifo,
    /// The controller did not progress within the polling budget.
    Timeout,
}

impl embedded_hal::i2c::Error for Error {
    fn kind(&self) -> ErrorKind {
        match self {
            Self::NoAcknowledge => ErrorKind::NoAcknowledge(NoAcknowledgeSource::Unknown),
            Self::ArbitrationLost => ErrorKind::ArbitrationLoss,
            Self::Fifo => ErrorKind::Overrun,
            _ => ErrorKind::Other,
        }
    }
}

/// I2C0 together with the GLB registers used to configure its clock and pins.
pub struct I2c0 {
    i2c: pac::I2c0,
    glb: pac::Glb,
    timeout_polls: u32,
}

impl I2c0 {
    /// Configure I2C0 on GPIO14 (SCL) and GPIO11 (SDA).
    ///
    /// `xclk_hz` must be the actual already-running XCLK frequency. This does
    /// not start an oscillator or initialize the system clock. Standard mode
    /// up to 100 kHz is supported. Takes ownership of GLB to prevent other
    /// safe code from changing the shared peripheral clock or these pins.
    pub fn new(i2c: pac::I2c0, glb: pac::Glb, xclk_hz: u32, frequency: u32) -> Result<Self, Error> {
        let (data, start, stop) = timing(xclk_hz, frequency)?;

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
            w.reg_gpio_14_pu().set_bit();
            w.reg_gpio_14_func_sel().bits(5);
            w.reg_gpio_14_int_mask().set_bit();
            w.reg_gpio_14_mode().bits(1)
        });
        glb.gpio_cfg11().write(|w| unsafe {
            w.reg_gpio_11_ie().set_bit();
            w.reg_gpio_11_smt().set_bit();
            w.reg_gpio_11_drv().bits(1);
            w.reg_gpio_11_pu().set_bit();
            w.reg_gpio_11_func_sel().bits(5);
            w.reg_gpio_11_int_mask().set_bit();
            w.reg_gpio_11_mode().bits(1)
        });
        reset(&i2c);
        i2c.period_data().write(|w| unsafe { w.bits(data) });
        i2c.period_start().write(|w| unsafe { w.bits(start) });
        i2c.period_stop().write(|w| unsafe { w.bits(stop) });

        Ok(Self {
            i2c,
            glb,
            timeout_polls: TIMEOUT_POLLS,
        })
    }

    /// Set the maximum number of consecutive polls without hardware progress.
    pub fn with_timeout_polls(mut self, polls: u32) -> Self {
        self.timeout_polls = polls.max(1);
        self
    }

    /// Return the owned peripherals after disabling the controller.
    pub fn release(self) -> (pac::I2c0, pac::Glb) {
        reset(&self.i2c);
        (self.i2c, self.glb)
    }

    async fn transfer(&mut self, address: u8, operations: &mut [Operation<'_>]) -> Result<(), Error> {
        if address > 0x7f {
            return Err(Error::InvalidAddress);
        }
        let plan = plan(operations)?;
        let mut data = [0u8; 256];
        let mut sub = [0u8; 4];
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
        reset(regs);
        let _guard = TransferGuard(regs);
        if plan.write_len != 0 && plan.read {
            regs.sub_address().write(|w| unsafe { w.bits(u32::from_le_bytes(sub)) });
        }
        regs.config().write(|w| unsafe {
            w.clock_synchronize().enable();
            w.slave_address().bits(address);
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
                wait(regs, self.timeout_polls, || {
                    regs.fifo_config_1().read().receive_count().bits() != 0
                })
                .await?;
                let word = regs.data_read().read().bits().to_le_bytes();
                chunk.copy_from_slice(&word[..chunk.len()]);
            }
        } else {
            for (index, chunk) in data[..plan.data_len].chunks(4).enumerate() {
                wait(regs, self.timeout_polls, || {
                    regs.fifo_config_1().read().transmit_count().bits() != 0
                })
                .await?;
                let mut word = [0u8; 4];
                word[..chunk.len()].copy_from_slice(chunk);
                regs.data_write().write(|w| unsafe { w.bits(u32::from_le_bytes(word)) });
                if index == 0 {
                    regs.config().modify(|_, w| w.master_enable().enable());
                }
            }
        }
        wait(regs, self.timeout_polls, || {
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

impl embedded_hal_async::i2c::I2c for I2c0 {
    async fn transaction(&mut self, address: u8, operations: &mut [Operation<'_>]) -> Result<(), Error> {
        self.transfer(address, operations).await
    }
}

impl embedded_hal::i2c::I2c for I2c0 {
    fn transaction(&mut self, address: u8, operations: &mut [Operation<'_>]) -> Result<(), Error> {
        let mut future = pin!(self.transfer(address, operations));
        let mut context = Context::from_waker(Waker::noop());
        loop {
            if let Poll::Ready(result) = future.as_mut().poll(&mut context) {
                return result;
            }
            core::hint::spin_loop();
        }
    }
}

struct Plan {
    read: bool,
    write_len: usize,
    data_len: usize,
}

fn plan(ops: &[Operation<'_>]) -> Result<Plan, Error> {
    let mut write_len = 0usize;
    let mut read_len = 0usize;
    let mut read = false;
    for op in ops {
        match op {
            Operation::Write(bytes) if !read && !bytes.is_empty() => {
                write_len = write_len.checked_add(bytes.len()).ok_or(Error::Unsupported)?;
            }
            Operation::Read(bytes) if !bytes.is_empty() => {
                read = true;
                read_len = read_len.checked_add(bytes.len()).ok_or(Error::Unsupported)?;
            }
            _ => return Err(Error::Unsupported),
        }
    }
    let data_len = if read { read_len } else { write_len };
    if data_len == 0 || data_len > 256 || (read && write_len > 4) {
        return Err(Error::Unsupported);
    }
    Ok(Plan {
        read,
        write_len,
        data_len,
    })
}

fn timing(clock: u32, frequency: u32) -> Result<(u32, u32, u32), Error> {
    if frequency == 0 || frequency > 100_000 {
        return Err(Error::InvalidFrequency);
    }
    let cycles = (u64::from(clock) + u64::from(frequency) - 1) / u64::from(frequency);
    if cycles < 20 {
        return Err(Error::InvalidFrequency);
    }
    let p0 = (cycles + 2) / 4;
    let p1 = p0;
    let p2 = cycles / 2 - p0;
    let p3 = cycles - p0 - p1 - p2;
    if p1 < 5 || [p0, p1, p2, p3, p0 + p3, p1 + p2].iter().any(|&p| p == 0 || p > 256) {
        return Err(Error::InvalidFrequency);
    }
    let pack =
        |p: [u64; 4]| -> u32 { (p[0] as u32) | ((p[1] as u32) << 8) | ((p[2] as u32) << 16) | ((p[3] as u32) << 24) };
    Ok((
        pack([p0 - 1, (p1 - 4).max(1), p2 - 1, p3 - 1]),
        pack([p0 - 1, p0 + p3 - 1, p1 + p2 - 1, p3 - 1]),
        pack([p0 - 1, p1 + p2 - 1, p0 - 1, p3 - 1]),
    ))
}

fn reset(regs: &pac::i2c::RegisterBlock) {
    regs.config().modify(|_, w| w.master_enable().disable());
    regs.fifo_config_0()
        .write(|w| w.transmit_clear().clear().receive_clear().clear());
    regs.interrupt().write(|w| {
        w.transfer_end_mask().mask();
        w.transmit_fifo_ready_mask().mask();
        w.receive_fifo_ready_mask().mask();
        w.not_acknowledged_mask().mask();
        w.arbitrate_lost_mask().mask();
        w.fifo_error_mask().mask();
        w.transfer_end_clear().clear();
        w.not_acknowledged_clear().clear();
        w.arbitrate_lost_clear().clear()
    });
}

struct TransferGuard<'a>(&'a pac::i2c::RegisterBlock);

impl Drop for TransferGuard<'_> {
    fn drop(&mut self) {
        reset(self.0);
    }
}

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
        remaining -= 1;
        if remaining == 0 {
            return Poll::Ready(Err(Error::Timeout));
        }
        cx.waker().wake_by_ref();
        Poll::Pending
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timing_rejects_unrepresentable_frequencies() {
        assert_eq!(
            timing(40_000_000, 100_000),
            Ok((0x6363_6063, 0x63c7_c763, 0x6363_c763))
        );
        assert!(timing(32_000_000, 100_000).is_ok());
        assert_eq!(timing(0, 100_000), Err(Error::InvalidFrequency));
        assert_eq!(timing(40_000_000, 0), Err(Error::InvalidFrequency));
        assert_eq!(timing(40_000_000, 400_000), Err(Error::InvalidFrequency));
        assert_eq!(timing(40_000_000, 1_000), Err(Error::InvalidFrequency));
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
}
