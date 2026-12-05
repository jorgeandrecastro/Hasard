use core::sync::atomic::{AtomicU8, AtomicU32, Ordering};

use hazard3_hal_internal::PeripheralType;

use super::irq::Wakers;
use crate::{pac, peripherals};

/// 1 (Common) + 4 (state machines).
pub(super) const PIO_USERS: u8 = 1 + 4;

/// Pin number relative to the PIO's GPIOBASE window.
///
/// Panics if the pin is outside the window chosen by `StateMachine::set_config`.
pub(super) fn pin_offset<PIO: Instance>(pin: u8) -> u8 {
    let base = if PIO::PIO.gpiobase().read().gpiobase() { 16 } else { 0 };
    match pin.checked_sub(base) {
        Some(rel) if rel < 32 => rel,
        _ => panic!(
            "pin {} is outside the PIO's GPIOBASE window {}..{}; call StateMachine::set_config first",
            pin,
            base,
            base + 32
        ),
    }
}

/// 64-bit "atomic" built from two 32-bit atomics guarded by a critical section.
pub(super) struct AtomicU64 {
    upper_32: AtomicU32,
    lower_32: AtomicU32,
}

impl AtomicU64 {
    const fn new(val: u64) -> Self {
        Self {
            upper_32: AtomicU32::new((val >> 32) as u32),
            lower_32: AtomicU32::new(val as u32),
        }
    }

    pub(super) fn load(&self, order: Ordering) -> u64 {
        let (upper, lower) = critical_section::with(|_| (self.upper_32.load(order), self.lower_32.load(order)));
        ((upper as u64) << 32) | lower as u64
    }

    pub(super) fn store(&self, val: u64, order: Ordering) {
        critical_section::with(|_| {
            self.upper_32.store((val >> 32) as u32, order);
            self.lower_32.store(val as u32, order);
        });
    }

    /// Bitwise-or `val` into the stored value, returning the previous value.
    pub(super) fn fetch_or(&self, val: u64) -> u64 {
        critical_section::with(|_| {
            let old =
                ((self.upper_32.load(Ordering::Relaxed) as u64) << 32) | self.lower_32.load(Ordering::Relaxed) as u64;
            let new = old | val;
            self.upper_32.store((new >> 32) as u32, Ordering::Relaxed);
            self.lower_32.store(new as u32, Ordering::Relaxed);
            old
        })
    }
}

/// Per-PIO-block state.
pub(crate) struct State {
    pub(super) users: AtomicU8,
    // make_pio_pin notionally takes ownership of the pin it is given, but the wrapped pin
    // cannot be treated as an owned resource since dropping it would have to deconfigure
    // the pin, breaking running state machines in the process. pins are also shared
    // between all state machines, which makes ownership even messier to track any
    // other way.
    pub(super) used_pins: AtomicU64,
    pub(super) wakers: Wakers,
}

impl State {
    const fn new() -> Self {
        Self {
            users: AtomicU8::new(0),
            used_pins: AtomicU64::new(0),
            wakers: Wakers::new(),
        }
    }
}

pub(super) fn on_pio_drop<PIO: Instance>() {
    let state = PIO::state();
    let users_state = critical_section::with(|_| {
        let val = state.users.load(Ordering::Acquire);
        state.users.store(val.saturating_sub(1), Ordering::Release);
        val
    });
    if users_state == 1 {
        let used_pins = state.used_pins.load(Ordering::Relaxed);
        let null = pac::io::vals::Gpio0CtrlFuncsel::Null as _;
        for i in 0..crate::gpio::BANK0_PIN_COUNT {
            if used_pins & (1 << i) != 0 {
                pac::IO_BANK0.gpio(i).ctrl().write(|w| w.set_funcsel(null));
            }
        }
    }
}

pub(super) trait SealedInstance {
    const PIO_NO: u8;
    const PIO: &'static crate::pac::pio::Pio;
    const FUNCSEL: crate::pac::io::vals::Gpio0CtrlFuncsel;
    fn state() -> &'static State;
}

/// PIO instance.
#[allow(private_bounds)]
pub trait Instance: SealedInstance + PeripheralType + Sized + Unpin {
    /// Interrupt for this peripheral.
    type Interrupt: crate::interrupt::typelevel::Interrupt;
}

macro_rules! impl_pio {
    ($name:ident, $pio:expr, $pac:ident, $funcsel:ident, $irq:ident) => {
        impl SealedInstance for peripherals::$name {
            const PIO_NO: u8 = $pio;
            const PIO: &'static pac::pio::Pio = &pac::$pac;
            const FUNCSEL: pac::io::vals::Gpio0CtrlFuncsel = pac::io::vals::Gpio0CtrlFuncsel::$funcsel;
            fn state() -> &'static State {
                static STATE: State = State::new();
                &STATE
            }
        }
        impl Instance for peripherals::$name {
            type Interrupt = crate::interrupt::typelevel::$irq;
        }
    };
}

impl_pio!(PIO0, 0, PIO0, Pio00, PIO0_IRQ_0);
impl_pio!(PIO1, 1, PIO1, Pio10, PIO1_IRQ_0);
impl_pio!(PIO2, 2, PIO2, Pio20, PIO2_IRQ_0);
