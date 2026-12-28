//! Optional `hasard-time-driver` integration backed by the RTOS tick (10ms).

use core::cell::RefCell;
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

    fn schedule_wake(&self, _at: u64, _waker: &core::task::Waker) {
        // WIP: no async executor/waker integration yet. Tasks should use sleep_ms().
    }
}

/// No-op init hook (RTOS tick already running). Kept for API symmetry.
pub fn init() {}
