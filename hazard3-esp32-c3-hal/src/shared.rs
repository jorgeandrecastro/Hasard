//! Sharing one I2C bus between several tasks and drivers.
//!
//! `I2c0` methods take `&mut self`, so a single driver owns the bus.
//! [`SharedI2c`] puts the bus behind an async lock and hands out cheap
//! [`SharedI2cDevice`] handles, each implementing
//! [`embedded_hal_async::i2c::I2c`]. Give one handle to each device driver
//! (display, sensor, ...).
//!
//! The lock is held for a whole `transaction`, so a transaction (which ends
//! with a single STOP, possibly after repeated STARTs) is never interleaved
//! with another one.
//!
//! ```rust,ignore
//! let bus = SharedI2c::new(I2c0::new(5, 4, Config::default())?);
//! let mut display = Ssd1306::new(bus.device());
//! let mut sensor = Bmp280::new(bus.device());
//! // `display` and `sensor` can now be used from different tasks.
//! ```
//!
//! `SharedI2c` is generic: it also wraps a [`TimedI2c`](super::TimedI2c) to
//! get a timeout on every device.
//!
//! Requires the `critical-section` crate (an implementation must be provided
//! by the application, as for the `i2c-irq` feature).

use core::cell::{RefCell, UnsafeCell};
use core::future::poll_fn;
use core::task::{Poll, Waker};

use critical_section::Mutex;
use embedded_hal_1::i2c::{ErrorType, Operation};
use embedded_hal_async::i2c::I2c as AsyncI2c;

/// Number of tasks that can wait for the bus without polling.
///
/// A further waiter still works but degrades to polling (it wakes itself
/// on every executor turn) until a slot frees up.
const MAX_WAITERS: usize = 4;

struct LockState {
    locked: bool,
    wakers: [Option<Waker>; MAX_WAITERS],
}

impl LockState {
    fn register(&mut self, waker: &Waker) {
        for slot in self.wakers.iter_mut() {
            if let Some(w) = slot {
                if w.will_wake(waker) {
                    return;
                }
            }
        }
        for slot in self.wakers.iter_mut() {
            if slot.is_none() {
                *slot = Some(waker.clone());
                return;
            }
        }
        waker.wake_by_ref();
    }
}

/// An I2C bus shared between several [`SharedI2cDevice`] handles.
pub struct SharedI2c<B> {
    state: Mutex<RefCell<LockState>>,
    bus: UnsafeCell<B>,
}

// SAFETY: `bus` is only accessed while holding the async lock, which is
// itself protected by a critical section.
unsafe impl<B: Send> Sync for SharedI2c<B> {}

impl<B> SharedI2c<B> {
    /// Wraps `bus` (an [`I2c0`](super::I2c0) or a [`TimedI2c`](super::TimedI2c)).
    pub const fn new(bus: B) -> Self {
        Self {
            state: Mutex::new(RefCell::new(LockState {
                locked: false,
                wakers: [const { None }; MAX_WAITERS],
            })),
            bus: UnsafeCell::new(bus),
        }
    }

    /// Direct access to the bus, e.g. to reconfigure it. Needs `&mut`, so no
    /// device handle can exist at that time.
    pub fn get_mut(&mut self) -> &mut B {
        self.bus.get_mut()
    }

    /// Gives the bus back.
    pub fn into_inner(self) -> B {
        self.bus.into_inner()
    }

    async fn lock(&self) -> Guard<'_, B> {
        poll_fn(|cx| {
            critical_section::with(|cs| {
                let mut st = self.state.borrow_ref_mut(cs);
                if st.locked {
                    st.register(cx.waker());
                    Poll::Pending
                } else {
                    st.locked = true;
                    Poll::Ready(())
                }
            })
        })
        .await;
        // No await between taking the lock and building the guard: cancelling
        // the future can never leave the lock taken.
        Guard { shared: self }
    }
}

impl<B: AsyncI2c> SharedI2c<B> {
    /// Creates a handle to the bus. Handles are cheap; make one per driver.
    pub fn device(&self) -> SharedI2cDevice<'_, B> {
        SharedI2cDevice { shared: self }
    }
}

/// Releases the lock and wakes the waiters when dropped (also on cancellation).
struct Guard<'a, B> {
    shared: &'a SharedI2c<B>,
}

impl<B> Drop for Guard<'_, B> {
    fn drop(&mut self) {
        let wakers = critical_section::with(|cs| {
            let mut st = self.shared.state.borrow_ref_mut(cs);
            st.locked = false;
            core::mem::take(&mut st.wakers)
        });
        // Woken outside the critical section: every waiter re-polls and the
        // first one takes the lock again.
        for w in wakers.into_iter().flatten() {
            w.wake();
        }
    }
}

/// A handle to a [`SharedI2c`] bus; implements the async `embedded-hal` I2C trait.
pub struct SharedI2cDevice<'a, B> {
    shared: &'a SharedI2c<B>,
}

impl<B> Clone for SharedI2cDevice<'_, B> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<B> Copy for SharedI2cDevice<'_, B> {}

impl<B: AsyncI2c> ErrorType for SharedI2cDevice<'_, B> {
    type Error = B::Error;
}

impl<B: AsyncI2c> AsyncI2c for SharedI2cDevice<'_, B> {
    async fn transaction(&mut self, address: u8, operations: &mut [Operation<'_>]) -> Result<(), Self::Error> {
        let _guard = self.shared.lock().await;
        // SAFETY: the async lock is held until `_guard` is dropped, so this is
        // the only live reference to the bus.
        let bus = unsafe { &mut *self.shared.bus.get() };
        AsyncI2c::transaction(bus, address, operations).await
    }
}