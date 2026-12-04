//! Software timeout for async transactions.
//!
//! The hardware bus timeout only detects SCL held low. It does not catch an
//! interrupt that never fires, a wedged controller or a slave that stretches
//! the clock "politely" forever. [`TimedI2c`] races each transaction against a
//! timer and returns [`Error::Timeout`] if the timer wins.
//!
//! The timer is any [`embedded_hal_async::delay::DelayNs`] (for instance the
//! one provided by `hazard3-time`).

use core::future::{Future, poll_fn};
use core::pin::pin;
use core::task::Poll;

use embedded_hal_1::i2c::{ErrorType, Operation};
use embedded_hal_async::delay::DelayNs;
use embedded_hal_async::i2c::I2c as AsyncI2c;

use crate::i2c::{Error, I2c0};

/// An [`I2c0`] whose async transactions are bounded in time.
///
/// The timeout covers the **whole transaction** (all its operations), not one
/// hardware run: size it for the slowest case, roughly
/// `bytes * 9 / frequency` plus margin.
///
/// On timeout the pending future is dropped, the controller is fully reset
/// and the bus is cleared (see [`I2c0::recover_bus`]), so the next transaction
/// starts from a clean state.
///
/// ```rust,ignore
/// let i2c = I2c0::new(5, 4, Config::default())?
///     .with_async_timeout(hazard3_time::Delay::new(), 50);
/// ```
pub struct TimedI2c<D: DelayNs> {
    bus: I2c0,
    delay: D,
    timeout_ms: u32,
}

impl I2c0 {
    /// Wraps the bus so that async transactions fail with [`Error::Timeout`]
    /// after `timeout_ms` milliseconds.
    pub fn with_async_timeout<D: DelayNs>(self, delay: D, timeout_ms: u32) -> TimedI2c<D> {
        TimedI2c {
            bus: self,
            delay,
            timeout_ms,
        }
    }
}

impl<D: DelayNs> TimedI2c<D> {
    /// Current timeout in milliseconds.
    pub fn timeout_ms(&self) -> u32 {
        self.timeout_ms
    }

    /// Changes the timeout for the next transactions.
    pub fn set_timeout_ms(&mut self, timeout_ms: u32) {
        self.timeout_ms = timeout_ms;
    }

    /// Gives the bus back, without the timeout.
    pub fn into_inner(self) -> I2c0 {
        self.bus
    }
}

impl<D: DelayNs> ErrorType for TimedI2c<D> {
    type Error = Error;
}

impl<D: DelayNs> AsyncI2c for TimedI2c<D> {
    async fn transaction(&mut self, address: u8, operations: &mut [Operation<'_>]) -> Result<(), Error> {
        let timeout_ms = self.timeout_ms;
        let bus = &mut self.bus;
        let delay = &mut self.delay;

        // `Some(result)`: the transaction finished first. `None`: the timer did.
        let outcome = {
            let mut tx = pin!(bus.run(address, operations, true));
            let mut timer = pin!(delay.delay_ms(timeout_ms));
            poll_fn(|cx| {
                if let Poll::Ready(r) = tx.as_mut().poll(cx) {
                    return Poll::Ready(Some(r));
                }
                if timer.as_mut().poll(cx).is_ready() {
                    return Poll::Ready(None);
                }
                Poll::Pending
            })
            .await
            // `tx` is dropped here, before the bus is touched again.
        };

        match outcome {
            Some(r) => r,
            None => {
                bus.recover();
                Err(Error::Timeout)
            }
        }
    }
}
