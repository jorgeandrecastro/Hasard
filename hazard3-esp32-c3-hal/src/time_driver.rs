//! Hazard3 time driver backed by ESP32-C3 SYSTIMER Unit 0.

use core::cell::RefCell;
use core::task::Waker;

use critical_section::{CriticalSection, Mutex};
use hazard3_time_driver::{Driver, time_driver_impl};
use hazard3_time_queue_utils::Queue;

use crate::pac;

const SYSTIMER_HZ: u64 = 16_000_000;
const COUNTER_MASK: u64 = (1 << 52) - 1;
const TICKS_TO_SYSTIMER: u64 = SYSTIMER_HZ / hazard3_time_driver::TICK_HZ;

struct Esp32C3TimeDriver {
    queue: Mutex<RefCell<Queue>>,
}

time_driver_impl!(static TIME_DRIVER: Esp32C3TimeDriver = Esp32C3TimeDriver {
    queue: Mutex::new(RefCell::new(Queue::new())),
});

fn systimer() -> pac::SYSTIMER {
    unsafe { pac::SYSTIMER::steal() }
}

fn read_counter() -> u64 {
    let timer = systimer();
    let unit = timer.unit0_op();

    unit.write(|w| w.update().set_bit());
    while !unit.read().value_valid().bit_is_set() {}

    loop {
        let lo = timer.unit0_value().lo().read().bits();
        let hi = timer.unit0_value().hi().read().bits();
        let lo2 = timer.unit0_value().lo().read().bits();
        if lo == lo2 {
            return (((hi as u64) << 32) | lo as u64) & COUNTER_MASK;
        }
    }
}

impl Esp32C3TimeDriver {
    fn set_alarm(&self, _cs: CriticalSection, timestamp: u64) -> bool {
        let timer = systimer();
        let now = self.now();

        if timestamp == u64::MAX {
            timer.conf().modify(|_, w| w.target0_work_en().clear_bit());
            return true;
        }
        if timestamp <= now {
            return false;
        }

        let raw = read_counter().wrapping_add((timestamp - now) * TICKS_TO_SYSTIMER) & COUNTER_MASK;
        timer.trgt(0).hi().write(|w| unsafe { w.hi().bits((raw >> 32) as u32) });
        timer.trgt(0).lo().write(|w| unsafe { w.lo().bits(raw as u32) });
        timer.comp_load(0).write(|w| w.load().set_bit());
        timer.conf().modify(|_, w| w.target0_work_en().set_bit());
        true
    }

    fn reprogram(&self, cs: CriticalSection) {
        let mut queue = self.queue.borrow(cs).borrow_mut();
        let mut next = queue.next_expiration(self.now());
        while !self.set_alarm(cs, next) {
            next = queue.next_expiration(self.now());
        }
    }
}

impl Driver for Esp32C3TimeDriver {
    fn now(&self) -> u64 {
        read_counter() / TICKS_TO_SYSTIMER
    }

    fn schedule_wake(&self, at: u64, waker: &Waker) {
        critical_section::with(|cs| {
            let mut queue = self.queue.borrow(cs).borrow_mut();
            if queue.schedule_wake(at, waker) {
                let mut next = queue.next_expiration(self.now());
                while !self.set_alarm(cs, next) {
                    next = queue.next_expiration(self.now());
                }
            }
        });
    }
}

/// Initialize SYSTIMER target 0 as the Hazard3 time driver.
pub fn init() {
    let timer = systimer();

    timer.conf().modify(|_, w| {
        w.target0_work_en().set_bit();
        w
    });
    timer.target0_conf().write(|w| unsafe {
        w.timer_unit_sel().clear_bit();
        w.period_mode().clear_bit();
        w.period().bits(0);
        w
    });
    timer.int_clr().write(|w| w.target0().clear_bit_by_one());
    timer.int_ena().write(|w| w.target0().set_bit());

    esp_hal::interrupt::bind_handler(
        esp_hal::peripherals::Interrupt::SYSTIMER_TARGET0,
        esp_hal::interrupt::InterruptHandler::new(
            systimer_target0_handler,
            esp_hal::interrupt::Priority::Priority1,
        ),
    );

    unsafe {
        core::arch::asm!("csrs mstatus, 0x8", options(nomem, nostack));
    }
}

extern "C" fn systimer_target0_handler() {
    let timer = systimer();
    timer.int_clr().write(|w| w.target0().clear_bit_by_one());

    critical_section::with(|cs| {
        TIME_DRIVER.reprogram(cs);
    });
}
