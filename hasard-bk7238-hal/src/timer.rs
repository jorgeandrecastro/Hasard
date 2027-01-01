//! Shared TIMER1/TIMER2 interrupt dispatch on `IRQ_TIMER`.
//!
//! Channels 0..=2 share the 26 MHz timer group and the single ICU
//! `IRQ_TIMER` line. TIMER0 is used by [`crate::time_driver`] as the
//! free-running microsecond time base, so this module exposes TIMER1
//! and TIMER2 to applications and to the time driver's alarm. A single
//! dispatcher owns the IRQ line, reads the W1C status bits in
//! `timer0_2_ctl`, clears every pending flag (including TIMER0's
//! overflow) and invokes the registered callback.
//!
//! [`init`] must be called once before [`start_periodic`] or
//! [`start_oneshot`]; it un-gates the 26 MHz timer clock and registers
//! the dispatcher on `IRQ_TIMER`. The application still unmasks IRQs
//! with [`crate::interrupt::unmask_irq`]. Registering another handler
//! directly on `IRQ_TIMER` replaces this dispatcher and is not
//! supported once this module (or the time driver) has initialised.
//!
//! Callbacks run in IRQ mode with IRQs masked and must be short. A
//! one-shot channel is disabled before its callback runs, so the
//! callback may re-arm it directly. Periods are in 26 MHz timer ticks
//! and must be non-zero; the hardware reload value is `period - 1`.

use core::cell::UnsafeCell;

use crate::interrupt;
use crate::pac;

/// 26 MHz XTAL clock of the TIMER0/1/2 group.
pub const TIMER_CLOCK_HZ: u32 = 26_000_000;

/// Callback invoked from `IRQ_TIMER`.
pub type Handler = fn();

/// Timer channel in the 26 MHz group.
#[repr(u8)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Channel {
    Timer1 = 1,
    Timer2 = 2,
}

impl Channel {
    const COUNT: usize = 2;

    fn slot(self) -> usize {
        (self as usize) - 1
    }

    fn hw_bit(self) -> u32 {
        1 << (self as u32)
    }

    fn int_bit(self) -> u32 {
        1 << (7 + self as u32)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    /// A timer period must be at least one 26 MHz clock cycle.
    ZeroPeriod,
    /// [`init`] has not been called.
    NotInitialized,
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum Mode {
    Periodic,
    OneShot,
}

#[derive(Clone, Copy)]
struct Slot {
    handler: Option<Handler>,
    mode: Mode,
}

const EMPTY_SLOT: Slot = Slot {
    handler: None,
    mode: Mode::Periodic,
};

struct State {
    initialized: bool,
    slots: [Slot; Channel::COUNT],
}

struct StateCell(UnsafeCell<State>);

// SAFETY: all access is serialized by IRQ masking on this single core.
unsafe impl Sync for StateCell {}

static STATE: StateCell = StateCell(UnsafeCell::new(State {
    initialized: false,
    slots: [EMPTY_SLOT; Channel::COUNT],
}));

const CTL_ENABLE_BITS: u32 = 0x7;
const CTL_CLKDIV_BITS: u32 = 0x7 << 3;
const CTL_INT_BITS: u32 = 0x7 << 7;
const CTL_KEEP_BITS: u32 = CTL_ENABLE_BITS | CTL_CLKDIV_BITS;

fn timer() -> pac::Timer {
    unsafe { pac::Timer::steal() }
}

/// Enable the 26 MHz timer clock and install the shared `IRQ_TIMER`
/// dispatcher. Safe to call more than once.
pub fn init(icu: &pac::Icu) {
    let state = interrupt::save_irq_state();
    let initialized = unsafe { (*STATE.0.get()).initialized };
    if !initialized {
        icu.peri_clk_pwd().modify(|_r, w| w.pwd_timer_26m_clk().clear_bit());
        icu.peri_clk_gating()
            .modify(|_r, w| w.clkgate_disable_timer_apb().clear_bit());
        let t = timer();
        t.timer0_2_ctl().modify(|_r, w| unsafe { w.timerctla_clkdiv().bits(0) });
        let _ = interrupt::register(pac::memory_map::IRQ_TIMER, timer_irq_dispatch);
        let _ = interrupt::enable_line(icu, pac::memory_map::IRQ_TIMER);
        unsafe { (*STATE.0.get()).initialized = true };
    }
    interrupt::restore_irq_state(state);
}

fn start(channel: Channel, period_cycles: u32, handler: Handler, mode: Mode) -> Result<(), Error> {
    if period_cycles == 0 {
        return Err(Error::ZeroPeriod);
    }
    let state = interrupt::save_irq_state();
    if !unsafe { (*STATE.0.get()).initialized } {
        interrupt::restore_irq_state(state);
        return Err(Error::NotInitialized);
    }

    unsafe {
        let slot = &mut (*STATE.0.get()).slots[channel.slot()];
        slot.handler = Some(handler);
        slot.mode = mode;
    }

    let t = timer();
    let reload = period_cycles - 1;
    match channel {
        Channel::Timer1 => t.timer1_cnt().write(|w| unsafe { w.bits(reload) }),
        Channel::Timer2 => t.timer2_cnt().write(|w| unsafe { w.bits(reload) }),
    };

    let ctl = t.timer0_2_ctl().read().bits();
    let base = ctl & CTL_KEEP_BITS;
    let bit = channel.hw_bit();
    let int_bit = channel.int_bit();
    t.timer0_2_ctl().write(|w| unsafe { w.bits((base & !bit) | int_bit) });
    t.timer0_2_ctl().write(|w| unsafe { w.bits(base | bit | int_bit) });

    interrupt::restore_irq_state(state);
    Ok(())
}

/// Start a periodic timer with a callback on `IRQ_TIMER`.
pub fn start_periodic(channel: Channel, period_cycles: u32, handler: Handler) -> Result<(), Error> {
    start(channel, period_cycles, handler, Mode::Periodic)
}

/// Start a one-shot timer with a callback on `IRQ_TIMER`.
///
/// The channel is disabled before the callback runs.
pub fn start_oneshot(channel: Channel, period_cycles: u32, handler: Handler) -> Result<(), Error> {
    start(channel, period_cycles, handler, Mode::OneShot)
}

/// Stop a channel, clear its pending flag and unregister its callback.
pub fn stop(channel: Channel) {
    let state = interrupt::save_irq_state();
    unsafe {
        let slot = &mut (*STATE.0.get()).slots[channel.slot()];
        slot.handler = None;
        slot.mode = Mode::Periodic;
    }
    let t = timer();
    let ctl = t.timer0_2_ctl().read().bits();
    let base = ctl & CTL_KEEP_BITS;
    let bit = channel.hw_bit();
    let int_bit = channel.int_bit();
    t.timer0_2_ctl().write(|w| unsafe { w.bits((base & !bit) | int_bit) });
    interrupt::restore_irq_state(state);
}

fn timer_irq_dispatch() {
    let t = timer();
    let ctl = t.timer0_2_ctl().read().bits();
    let pending = ctl & CTL_INT_BITS;
    if pending == 0 {
        return;
    }

    let slots = unsafe { (*STATE.0.get()).slots };
    let mut disable = 0u32;
    let mut callbacks = [None; Channel::COUNT];
    for (idx, channel) in [Channel::Timer1, Channel::Timer2].into_iter().enumerate() {
        if pending & channel.int_bit() != 0 {
            let slot = slots[idx];
            if slot.handler.is_none() || slot.mode == Mode::OneShot {
                disable |= channel.hw_bit();
            }
            callbacks[idx] = slot.handler;
        }
    }

    let base = ctl & CTL_KEEP_BITS;
    t.timer0_2_ctl()
        .write(|w| unsafe { w.bits((base & !disable) | pending) });

    for handler in callbacks.into_iter().flatten() {
        handler();
    }
}
