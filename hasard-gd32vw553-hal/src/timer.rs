//! General-purpose timer PWM output (TIMER0/1/2, channels 0-3).
//!
//! Registers are accessed by offset from the timer base (SPL
//! `gd32vw55x_timer.h` layout) rather than through the PAC register
//! blocks: TIMER1's counter registers are 32-bit (`CNT32`/`CARL32`)
//! while TIMER0/2 are 16-bit, but the PWM-relevant layout (CTL0,
//! CHCTL0/1/2, PSC, CAR, CHxCV) is identical, and raw accesses keep
//! one code path for all three timers. Call [`PwmChannel::init`]
//! once per timer (any channel; it reconfigures PSC/CAR/CNT), then
//! route the pin to the channel's alternate function (e.g.
//! TIMER1_CH2 on PA2, AF1) and drive duty cycles per channel.
//!
//! Complementary outputs, dead-time, repetition triggers and input
//! capture are not covered yet.

use crate::pac;

// Register offsets from the timer base (SPL gd32vw55x_timer.h).
const CTL0: usize = 0x00;
const CHCTL0: usize = 0x18;
const CHCTL1: usize = 0x1C;
const CHCTL2: usize = 0x20;
const CNT: usize = 0x24;
const PSC: usize = 0x28;
const CAR: usize = 0x2C;
const CREP: usize = 0x30;
const CH0CV: usize = 0x34;

/// CTL0.CEN (counter enable).
const CTL0_CEN: u32 = 1 << 0;

unsafe fn read32(addr: usize) -> u32 {
    unsafe { core::ptr::read_volatile(addr as *const u32) }
}

unsafe fn write32(addr: usize, value: u32) {
    unsafe { core::ptr::write_volatile(addr as *mut u32, value) }
}

/// A general-purpose timer instance, at base address `BASE`
/// (`pac::memory_map::TIMER0_BASE`, `TIMER1_BASE` or `TIMER2_BASE`).
#[derive(Clone, Copy, Debug)]
pub struct Pwm<const BASE: usize> {
    _priv: (),
}

impl<const BASE: usize> Pwm<BASE> {
    /// Creates a timer handle (no register is touched yet).
    pub const fn new() -> Self {
        Self { _priv: () }
    }
}

impl<const BASE: usize> Default for Pwm<BASE> {
    fn default() -> Self {
        Self::new()
    }
}

/// One PWM output channel (`CH` = 0..=3) of a timer at base `BASE`.
#[derive(Clone, Copy, Debug)]
pub struct PwmChannel<const BASE: usize, const CH: u8> {
    _priv: (),
}

impl<const BASE: usize, const CH: u8> PwmChannel<BASE, CH> {
    /// Creates a channel handle (no register is touched yet).
    pub const fn new() -> Self {
        Self { _priv: () }
    }

    fn reg(offset: usize) -> usize {
        BASE + offset
    }

    unsafe fn rmw(offset: usize, f: impl Fn(u32) -> u32) {
        let addr = Self::reg(offset);
        unsafe { write32(addr, f(read32(addr))) };
    }

    fn chctl_reg() -> usize {
        // CH0/CH1 live in CHCTL0, CH2/CH3 in CHCTL1 (8-bit nibbles).
        if CH < 2 { CHCTL0 } else { CHCTL1 }
    }

    fn nibble_shift() -> u32 {
        u32::from(CH % 2) * 8
    }

    /// Configures the timer for PWM at `frequency_hz` from
    /// `input_clock_hz` and enables this channel (duty 0 until the
    /// first `set_duty_*` call). Reconfigures PSC/CAR/CNT of the
    /// whole timer: call once per timer (any channel), then drive
    /// duties per channel.
    ///
    /// # Panics
    ///
    /// Panics if `CH` > 3 (const-generic misuse).
    pub fn init(&self, input_clock_hz: u32, frequency_hz: u32) {
        assert!(CH <= 3, "timer channel must be 0..=3");
        let period = (input_clock_hz / frequency_hz.max(1)).max(2);
        let mut psc: u32 = 0;
        while psc < 0xFFFF && period / (psc + 1) > 0x1_0000 {
            psc += 1;
        }
        let car = (period / (psc + 1)).saturating_sub(1).min(0xFFFF);

        unsafe {
            // Stop the counter while reconfiguring.
            Self::rmw(CTL0, |v| v & !CTL0_CEN);
            write32(Self::reg(PSC), psc);
            write32(Self::reg(CAR), car);
            write32(Self::reg(CNT), 0);
            write32(Self::reg(CREP), 0);

            // Output-compare mode PWM1 (COMCTL = 0b110) for this
            // channel's nibble; clear MS/COMFEN/COMSEN/COMCEN there.
            let shift = Self::nibble_shift();
            let mask: u32 = 0xFF << shift;
            let mode_bits: u32 = 0b110 << (shift + 4);
            Self::rmw(Self::chctl_reg(), |v| (v & !mask) | mode_bits);

            // Channel enable (CHxEN), no complementary output, active-high.
            let en_bit = 1u32 << (u32::from(CH) * 4);
            Self::rmw(CHCTL2, |mut v| {
                v |= en_bit;
                v &= !(0b1110 << (u32::from(CH) * 4));
                v
            });

            write32(Self::reg(CH0CV + 4 * CH as usize), 0);
            Self::rmw(CTL0, |v| v | CTL0_CEN);
        }
    }

    /// Sets the duty cycle in timer ticks (clamped to period ticks).
    pub fn set_duty_raw(&self, ticks: u32) {
        let car = unsafe { read32(Self::reg(CAR)) };
        let clamped = ticks.min(car.saturating_add(1));
        unsafe { write32(Self::reg(CH0CV + 4 * CH as usize), clamped) };
    }

    /// Sets the duty cycle as a percentage (0-100) of the period
    /// configured by the last [`init`](Self::init) call.
    pub fn set_duty_percent(&self, percent: u8) {
        let car = unsafe { read32(Self::reg(CAR)) };
        let period = u64::from(car) + 1;
        let ticks = (period * u64::from(percent.min(100)) / 100) as u32;
        self.set_duty_raw(ticks);
    }

    /// Enables this channel's output (CHxEN).
    pub fn enable(&self) {
        let en_bit = 1u32 << (u32::from(CH) * 4);
        unsafe { Self::rmw(CHCTL2, |v| v | en_bit) };
    }

    /// Disables this channel's output (forces the inactive level).
    pub fn disable(&self) {
        let en_bit = 1u32 << (u32::from(CH) * 4);
        unsafe { Self::rmw(CHCTL2, |v| v & !en_bit) };
    }
}

impl<const BASE: usize, const CH: u8> Default for PwmChannel<BASE, CH> {
    fn default() -> Self {
        Self::new()
    }
}

/// TIMER0 PWM channel.
pub type Timer0Pwm<const CH: u8> = PwmChannel<{ pac::memory_map::TIMER0_BASE }, CH>;
/// TIMER1 PWM channel (32-bit counter timer).
pub type Timer1Pwm<const CH: u8> = PwmChannel<{ pac::memory_map::TIMER1_BASE }, CH>;
/// TIMER2 PWM channel.
pub type Timer2Pwm<const CH: u8> = PwmChannel<{ pac::memory_map::TIMER2_BASE }, CH>;
