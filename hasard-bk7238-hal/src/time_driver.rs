//! Free-running TIMER0 tick for `hasard-time` users (polling only).
//!
//! TIMER0 counts at the 26 MHz XTAL clock (prescaler 1, period set to
//! the 32-bit maximum), so `now_micros()` is `CNT / 26`. A software
//! high word extends the counter across the ~165 s wrap, so
//! `hasard-time` deadlines stay monotonic past it. `now_micros()` must
//! be called at least once per wrap period (the caller or a periodic
//! task has to poll it); after a longer gap a missed wrap cannot be
//! recovered from the 32-bit hardware counter alone.
//!
//! `schedule_wake` is a no-op: the intended consumer is a noop-waker
//! `block_on` that spin-polls `now()`, which is all the SSD1306 init
//! delay needs.
//!
//! The application enables `tick-hz-1_000_000` on `hasard-time-driver`
//! so its tick rate matches the microsecond `now()` here, registers
//! [`TimerDriver`] with `time_driver_impl!`, and calls [`init`] once
//! before any timed await.

use core::cell::UnsafeCell;
#[cfg(feature = "time-driver")]
use core::task::Waker;

use crate::pac;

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

// SAFETY: the HAL is polling-only and interrupts are masked; no IRQ or
// second core can call now_micros() concurrently.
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

/// Start TIMER0 as a free-running counter (period = u32::MAX).
pub fn init(icu: &pac::Icu, timer: &pac::Timer) {
    icu.peri_clk_pwd().modify(|_r, w| w.pwd_timer_26m_clk().clear_bit());
    icu.peri_clk_gating()
        .modify(|_r, w| w.clkgate_disable_timer_apb().clear_bit());
    unsafe { *TICK_STATE.0.get() = (0, 0) };
    timer.timer0_cnt().write(|w| unsafe { w.bits(u32::MAX) });
    timer.timer0_2_ctl().modify(|_r, w| {
        unsafe { w.timerctla_clkdiv().bits(0) };
        w.timerctl0_int_bit().clear_bit();
        w.timerctl0_en_bit().set_bit()
    });
}

/// Microseconds since [`init`], extended across the 32-bit timer wrap.
///
/// `timer0_cnt` is the period/reload register (constant `u32::MAX`
/// here); the live count must be latched through `READ_CTL` and read
/// from `READ_VALUE` instead. A software high word counts wraps so
/// `hasard-time` deadlines stay monotonic past ~165 s.
pub fn now_micros() -> u64 {
    let cnt = read_counter();
    // SAFETY: single-core cooperative polling, no interrupts enabled.
    let state = unsafe { &mut *TICK_STATE.0.get() };
    let (last, high) = *state;
    let high = if cnt < last { high + (1u64 << 32) } else { high };
    *state = (cnt, high);
    (high + u64::from(cnt)) / u64::from(TIMER_CLOCK_HZ / 1_000_000)
}

/// `hasard-time-driver` driver backed by TIMER0 (feature `time-driver`).
#[cfg(feature = "time-driver")]
pub struct TimerDriver;

#[cfg(feature = "time-driver")]
impl hasard_time_driver::Driver for TimerDriver {
    fn now(&self) -> u64 {
        now_micros()
    }

    fn schedule_wake(&self, _at: u64, _waker: &Waker) {}
}
