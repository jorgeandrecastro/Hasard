//! Free-running TIMER0 tick and IRQ-driven TIMER2 alarm for `hasard-time`.
//!
//! TIMER0 counts at the 26 MHz XTAL clock (prescaler 1, period set to
//! the 32-bit maximum), so `now_micros()` is `CNT / 26`. A software
//! high word extends the counter across the ~165 s wrap, so
//! `hasard-time` deadlines stay monotonic past it. `now_micros()` masks
//! IRQs while updating the high word so it is safe from both task and
//! IRQ context, but must still be called at least once per wrap period
//! for the high word to follow the hardware counter.
//!
//! With the `time-driver` feature, `schedule_wake` parks up to four
//! task wakers and arms TIMER2 as a one-shot alarm through the shared
//! [`crate::timer`] dispatcher. The alarm callback wakes every deadline
//! that is due and re-arms TIMER2 for the next pending deadline.
//! Deadlines beyond the 32-bit timer range are re-armed automatically;
//! if all four slots are occupied by different tasks, a new waker is
//! woken immediately so it re-polls instead of sleeping forever.
//!
//! The application enables `tick-hz-1_000_000` on `hasard-time-driver`
//! so its tick rate matches the microsecond `now()` here, registers
//! [`TimerDriver`] with `time_driver_impl!`, calls [`init`] once before
//! any timed await, and unmasks IRQs with
//! [`crate::interrupt::unmask_irq`]. TIMER1 remains free for
//! application use through [`crate::timer`]; TIMER2 is reserved for the
//! time driver's alarm.

use core::cell::UnsafeCell;
#[cfg(feature = "time-driver")]
use core::task::Waker;

use crate::interrupt;
use crate::pac;
#[cfg(feature = "time-driver")]
use crate::timer::{self, Channel};

/// TIMER0 input clock (26 MHz XTAL, SDK bk_timer group A clock).
pub const TIMER_CLOCK_HZ: u32 = 26_000_000;

/// TIMER0 live count register (`TIMER0_2_READ_VALUE`, SDK
/// `bk_timer.h`: `PWM_NEW_BASE + 5 * 4`). Missing from the generated
/// PAC register block, which only has the latch control at +0x10.
const TIMER0_2_READ_VALUE: usize = pac::memory_map::TIMER_BASE + 0x14;

/// Latch and read the live TIMER0 counter (SDK `bk_timer_ctrl`
/// `TIMER_READ_VALUE`: select channel 0, start the read op, poll the
/// op bit clear, then read `TIMER0_2_READ_VALUE`).
struct TickState(UnsafeCell<(u32, u64)>);

// SAFETY: single-core state; accessed only inside IRQ-masked sections.
unsafe impl Sync for TickState {}

static TICK_STATE: TickState = TickState(UnsafeCell::new((0, 0)));

fn read_counter() -> u32 {
    let timer = unsafe { pac::Timer::steal() };
    timer.timer0_2_read_ctl().write(|w| {
        unsafe { w.timer0_2_read_index().bits(0) };
        w.timer0_2_read_op_bit().set_bit()
    });
    while timer.timer0_2_read_ctl().read().timer0_2_read_op_bit().bit_is_set() {}
    unsafe { (TIMER0_2_READ_VALUE as *const u32).read_volatile() }
}

#[cfg(feature = "time-driver")]
const _: () = assert!(
    hasard_time_driver::TICK_HZ == 1_000_000,
    "hasard-bk7238-hal time-driver requires tick-hz-1_000_000"
);

#[cfg(feature = "time-driver")]
const WAKE_SLOTS: usize = 4;

#[cfg(feature = "time-driver")]
struct Parked {
    at: u64,
    waker: Waker,
}

#[cfg(feature = "time-driver")]
struct AlarmState {
    slots: [Option<Parked>; WAKE_SLOTS],
    armed_for: Option<u64>,
}

#[cfg(feature = "time-driver")]
struct AlarmCell(UnsafeCell<AlarmState>);

// SAFETY: single-core state; access is serialized by IRQ masking.
#[cfg(feature = "time-driver")]
unsafe impl Sync for AlarmCell {}

#[cfg(feature = "time-driver")]
static ALARM: AlarmCell = AlarmCell(UnsafeCell::new(AlarmState {
    slots: [None, None, None, None],
    armed_for: None,
}));

/// Start TIMER0 as a free-running counter (period = u32::MAX).
pub fn init(icu: &pac::Icu, timer: &pac::Timer) {
    #[cfg(feature = "time-driver")]
    crate::timer::init(icu);

    icu.peri_clk_pwd().modify(|_r, w| w.pwd_timer_26m_clk().clear_bit());
    icu.peri_clk_gating()
        .modify(|_r, w| w.clkgate_disable_timer_apb().clear_bit());

    let irq = interrupt::save_irq_state();
    unsafe { *TICK_STATE.0.get() = (0, 0) };
    timer.timer0_cnt().write(|w| unsafe { w.bits(u32::MAX) });
    timer.timer0_2_ctl().modify(|_r, w| {
        unsafe { w.timerctla_clkdiv().bits(0) };
        w.timerctl0_int_bit().clear_bit();
        w.timerctl0_en_bit().set_bit()
    });
    #[cfg(feature = "time-driver")]
    {
        timer::stop(Channel::Timer2);
        unsafe {
            let alarm = &mut *ALARM.0.get();
            for slot in alarm.slots.iter_mut() {
                *slot = None;
            }
            alarm.armed_for = None;
        }
    }
    interrupt::restore_irq_state(irq);
}

/// Microseconds since [`init`], extended across the 32-bit timer wrap.
///
/// `timer0_cnt` is the period/reload register (constant `u32::MAX`
/// here); the live count must be latched through `READ_CTL` and read
/// from `READ_VALUE` instead. A software high word counts wraps so
/// `hasard-time` deadlines stay monotonic past ~165 s.
pub fn now_micros() -> u64 {
    let irq = interrupt::save_irq_state();
    let cnt = read_counter();
    let state = unsafe { &mut *TICK_STATE.0.get() };
    let (last, high) = *state;
    let high = if cnt < last { high + (1u64 << 32) } else { high };
    *state = (cnt, high);
    let micros = (high + u64::from(cnt)) / u64::from(TIMER_CLOCK_HZ / 1_000_000);
    interrupt::restore_irq_state(irq);
    micros
}

#[cfg(feature = "time-driver")]
fn delay_cycles(at: u64, now: u64) -> u32 {
    let cycles = at
        .saturating_sub(now)
        .saturating_mul(u64::from(TIMER_CLOCK_HZ / 1_000_000));
    cycles.clamp(1, u64::from(u32::MAX)) as u32
}

#[cfg(feature = "time-driver")]
fn earliest(slots: &[Option<Parked>; WAKE_SLOTS]) -> Option<u64> {
    slots
        .iter()
        .filter_map(|slot| slot.as_ref().map(|parked| parked.at))
        .min()
}

#[cfg(feature = "time-driver")]
fn arm_locked(at: u64, now: u64) -> bool {
    timer::start_oneshot(Channel::Timer2, delay_cycles(at, now), on_alarm).is_ok()
}

#[cfg(feature = "time-driver")]
fn on_alarm() {
    let now = now_micros();
    let mut due: [Option<Waker>; WAKE_SLOTS] = [None, None, None, None];
    let irq = interrupt::save_irq_state();
    {
        let alarm = unsafe { &mut *ALARM.0.get() };
        alarm.armed_for = None;
        for (idx, slot) in alarm.slots.iter_mut().enumerate() {
            if slot.as_ref().is_some_and(|parked| parked.at <= now) {
                due[idx] = slot.take().map(|parked| parked.waker);
            }
        }
        if let Some(next) = earliest(&alarm.slots) {
            if arm_locked(next, now) {
                alarm.armed_for = Some(next);
            }
        }
    }
    interrupt::restore_irq_state(irq);
    for waker in due.into_iter().flatten() {
        waker.wake();
    }
}

/// `hasard-time-driver` driver backed by TIMER0 (feature `time-driver`).
#[cfg(feature = "time-driver")]
pub struct TimerDriver;

#[cfg(feature = "time-driver")]
impl hasard_time_driver::Driver for TimerDriver {
    fn now(&self) -> u64 {
        now_micros()
    }

    fn schedule_wake(&self, at: u64, waker: &Waker) {
        let irq = interrupt::save_irq_state();
        let now = now_micros();
        if at <= now.saturating_add(2) {
            interrupt::restore_irq_state(irq);
            waker.wake_by_ref();
            return;
        }

        let mut full = false;
        {
            let alarm = unsafe { &mut *ALARM.0.get() };
            let mut placed = false;
            for slot in alarm.slots.iter_mut() {
                if let Some(parked) = slot.as_mut() {
                    if parked.waker.will_wake(waker) {
                        if at < parked.at {
                            parked.at = at;
                        }
                        placed = true;
                        break;
                    }
                }
            }
            if !placed {
                for slot in alarm.slots.iter_mut() {
                    if slot.is_none() {
                        *slot = Some(Parked {
                            at,
                            waker: waker.clone(),
                        });
                        placed = true;
                        break;
                    }
                }
            }
            if !placed {
                full = true;
            } else if let Some(next) = earliest(&alarm.slots) {
                if alarm.armed_for != Some(next) && arm_locked(next, now) {
                    alarm.armed_for = Some(next);
                }
            }
        }
        interrupt::restore_irq_state(irq);
        if full {
            waker.wake_by_ref();
        }
    }
}
