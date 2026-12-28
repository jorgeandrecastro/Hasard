//! Optional `hasard-time-driver` integration backed by the RTOS tick (10ms = 100Hz).

use core::cell::RefCell;
use core::task::Waker;

use critical_section::Mutex;
use hasard_time_driver::{Driver, time_driver_impl};
use hasard_time_queue_utils::Queue;

time_driver_impl!(
    static TIME_DRIVER: RtosDriver = RtosDriver {
        queue: Mutex::new(RefCell::new(Queue::new())),
    }
);

struct RtosDriver {
    queue: Mutex<RefCell<Queue>>,
}

impl Driver for RtosDriver {
    fn now(&self) -> u64 {
        crate::port::ticks() as u64
    }

    fn schedule_wake(&self, at: u64, waker: &Waker) {
        critical_section::with(|cs| {
            let mut q = self.queue.borrow_ref_mut(cs);
            let _ = q.schedule_wake(at, waker);
        });
        // If already due, wake on next poll/tick.
    }
}

/// Drain expired wakes. Called from the RTOS tick handler.
pub(crate) fn on_tick(now: u64) {
    critical_section::with(|cs| {
        let mut q = TIME_DRIVER.queue.borrow_ref_mut(cs);
        // next_expiration dequeues expired timers and wakes their wakers.
        let _ = q.next_expiration(now);
    });
}

/// No-op init hook (RTOS tick already running). Kept for API symmetry.
pub fn init() {}
