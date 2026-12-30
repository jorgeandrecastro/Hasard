//! LEDC PWM driver for ESP32-C3.
//!
//! 6 low-speed channels, 4 timers, APB clock (80 MHz). Each channel outputs
//! PWM on a GPIO through the GPIO matrix, so any output-capable pin works.
//!
//! ```ignore
//! use hasard_esp32_c3_hal::ledc::{Channel, Duty, Ledc, Timer, TimerConfig};
//!
//! let mut ledc = Ledc::new()?;
//! ledc.configure_timer(
//!     Timer::Timer0,
//!     TimerConfig::new().frequency_hz(5_000).duty(Duty::Bits10),
//! )?;
//! ledc.configure_channel(Channel::Ch0, 8, Timer::Timer0)?; // onboard LED
//! ledc.set_duty_percent(Channel::Ch0, 25)?;
//! ```
//!
//! `duty` is in timer ticks: range `0..(1 << duty_bits)`. `set_duty_percent`
//! maps 0-100% to that range. Only one `Ledc` instance may exist at a time.

use core::fmt;
use core::sync::atomic::{AtomicBool, Ordering};

use crate::pac;

const MAX_PIN: u8 = 21;
const APB_HZ: u32 = 80_000_000;
const DIV_MIN: u32 = 256; // 1.0 in Q8
const DIV_MAX: u32 = 0x3F_FFFF; // 18-bit field

/// GPIO matrix output index for "constant GPIO" (not used as a signal source).
const SIG_GPIO_OUT: u8 = 128;

static IN_USE: AtomicBool = AtomicBool::new(false);

fn acquire() -> Result<(), Error> {
    if IN_USE.load(Ordering::Acquire) {
        return Err(Error::InUse);
    }
    IN_USE.store(true, Ordering::Release);
    Ok(())
}

fn regs() -> pac::LEDC {
    unsafe { pac::LEDC::steal() }
}

/// LEDC low-speed channel.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[repr(u8)]
pub enum Channel {
    Ch0 = 0,
    Ch1 = 1,
    Ch2 = 2,
    Ch3 = 3,
    Ch4 = 4,
    Ch5 = 5,
}

impl Channel {
    const fn idx(self) -> usize {
        self as usize
    }

    /// GPIO matrix signal index for this low-speed channel output.
    const fn signal(self) -> u8 {
        match self {
            Self::Ch0 => 45,
            Self::Ch1 => 46,
            Self::Ch2 => 47,
            Self::Ch3 => 48,
            Self::Ch4 => 49,
            Self::Ch5 => 50,
        }
    }
}

/// LEDC low-speed timer.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[repr(u8)]
pub enum Timer {
    Timer0 = 0,
    Timer1 = 1,
    Timer2 = 2,
    Timer3 = 3,
}

impl Timer {
    const fn idx(self) -> usize {
        self as usize
    }
}

/// Duty resolution in bits (1-14 on ESP32-C3).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[repr(u8)]
pub enum Duty {
    Bits1 = 1,
    Bits2 = 2,
    Bits3 = 3,
    Bits4 = 4,
    Bits5 = 5,
    Bits6 = 6,
    Bits7 = 7,
    Bits8 = 8,
    Bits9 = 9,
    Bits10 = 10,
    Bits11 = 11,
    Bits12 = 12,
    Bits13 = 13,
    Bits14 = 14,
}

impl Duty {
    /// Maximum duty value for this resolution (`2^bits`).
    pub const fn max(self) -> u32 {
        1u32 << (self as u32)
    }
}

/// Timer configuration.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub struct TimerConfig {
    pub frequency_hz: u32,
    pub duty: Duty,
}

impl TimerConfig {
    pub const fn new() -> Self {
        Self {
            frequency_hz: 1_000,
            duty: Duty::Bits10,
        }
    }

    #[must_use]
    pub const fn frequency_hz(mut self, hz: u32) -> Self {
        self.frequency_hz = hz;
        self
    }

    #[must_use]
    pub const fn duty(mut self, duty: Duty) -> Self {
        self.duty = duty;
        self
    }
}

impl Default for TimerConfig {
    fn default() -> Self {
        Self::new()
    }
}

/// LEDC errors.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Error {
    /// Invalid pin, frequency, or duty value.
    InvalidArgument,
    /// `frequency_hz * 2^duty_bits` cannot be represented with the APB divider.
    Unrepresentable,
    /// An `Ledc` instance already exists.
    InUse,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::InvalidArgument => "invalid LEDC argument",
            Self::Unrepresentable => "LEDC frequency/resolution not representable",
            Self::InUse => "LEDC is already in use",
        })
    }
}

impl core::error::Error for Error {}

fn pin_is_valid(pin: u8) -> bool {
    pin <= MAX_PIN && !(12..=17).contains(&pin)
}

fn configure_output_pin(pin: u8, signal: u8) {
    let io_mux = unsafe { pac::IO_MUX::steal() };
    let gpio = unsafe { pac::GPIO::steal() };

    io_mux.gpio(pin as usize).modify(|_, w| unsafe { w.mcu_sel().bits(1) });
    gpio.func_out_sel_cfg(pin as usize).write(|w| unsafe {
        w.out_sel().bits(signal);
        w.oen_sel().set_bit()
    });
    gpio.enable_w1ts().write(|w| unsafe { w.bits(1 << pin) });
}

fn release_output_pin(pin: u8) {
    let gpio = unsafe { pac::GPIO::steal() };
    gpio.func_out_sel_cfg(pin as usize).write(|w| unsafe {
        w.out_sel().bits(SIG_GPIO_OUT);
        w.oen_sel().clear_bit()
    });
    gpio.enable_w1tc().write(|w| unsafe { w.bits(1 << pin) });
}

/// ESP32-C3 LEDC PWM controller.
pub struct Ledc {
    duty_bits: [u8; 4],
    channel_pin: [Option<u8>; 6],
}

impl Ledc {
    /// Enables the LEDC clock and selects the APB clock source.
    pub fn new() -> Result<Self, Error> {
        acquire()?;

        let system = unsafe { pac::SYSTEM::steal() };
        system.perip_clk_en0().modify(|_, w| w.ledc_clk_en().set_bit());
        system.perip_rst_en0().modify(|_, w| w.ledc_rst().set_bit());
        system.perip_rst_en0().modify(|_, w| w.ledc_rst().clear_bit());

        let r = regs();
        r.conf().modify(|_, w| unsafe {
            w.apb_clk_sel().bits(1);
            w.clk_en().set_bit()
        });

        Ok(Self {
            duty_bits: [10; 4],
            channel_pin: [None; 6],
        })
    }

    /// Configures a timer's frequency and duty resolution.
    pub fn configure_timer(&mut self, timer: Timer, config: TimerConfig) -> Result<(), Error> {
        if config.frequency_hz == 0 {
            return Err(Error::InvalidArgument);
        }
        let duty_bits = config.duty as u32;
        let precision = 1u64 << duty_bits;
        let divisor = ((APB_HZ as u64) << 8) / (config.frequency_hz as u64) / precision;
        if !(DIV_MIN as u64..=DIV_MAX as u64).contains(&divisor) {
            return Err(Error::Unrepresentable);
        }

        let r = regs();
        r.timer_conf(timer.idx()).modify(|_, w| unsafe {
            w.rst().clear_bit();
            w.pause().clear_bit();
            w.clk_div().bits(divisor as u32);
            w.duty_res().bits(duty_bits as u8);
            // 0 = APB_CLK (80 MHz), 1 = REF_TICK.
            w.tick_sel().clear_bit()
        });
        r.timer_conf(timer.idx()).modify(|_, w| w.para_up().set_bit());
        self.duty_bits[timer.idx()] = duty_bits as u8;
        Ok(())
    }

    /// Routes a channel's output to `pin` and binds it to `timer`.
    ///
    /// The pin must be an output-capable GPIO (0-21, excluding flash pins
    /// 12-17). Reconfiguring a channel releases its previous pin.
    pub fn configure_channel(&mut self, channel: Channel, pin: u8, timer: Timer) -> Result<(), Error> {
        if !pin_is_valid(pin) {
            return Err(Error::InvalidArgument);
        }
        if let Some(old) = self.channel_pin[channel.idx()].replace(pin)
            && old != pin
        {
            release_output_pin(old);
        }
        configure_output_pin(pin, channel.signal());

        let r = regs();
        let idx = channel.idx();
        r.ch_hpoint(idx).write(|w| unsafe { w.hpoint().bits(0) });
        r.ch_conf0(idx).modify(|_, w| unsafe {
            w.sig_out_en().set_bit();
            w.idle_lv().clear_bit();
            w.timer_sel().bits(timer.idx() as u8)
        });
        r.ch_conf0(idx).modify(|_, w| w.para_up().set_bit());
        Ok(())
    }

    /// Sets the raw duty in ticks (`0..=2^duty_bits` of the channel's timer).
    pub fn set_duty(&mut self, channel: Channel, duty: u32) -> Result<(), Error> {
        let idx = channel.idx();
        let timer_sel = regs().ch_conf0(idx).read().timer_sel().bits() as usize;
        let max = 1u32 << self.duty_bits[timer_sel];
        if duty > max {
            return Err(Error::InvalidArgument);
        }
        let r = regs();
        r.ch_duty(channel.idx())
            .write(|w| unsafe { w.duty().bits(duty as u32) });
        r.ch_conf0(channel.idx()).modify(|_, w| w.para_up().set_bit());
        Ok(())
    }

    /// Sets duty as a percentage (0-100) of the timer's range.
    pub fn set_duty_percent(&mut self, channel: Channel, percent: u8) -> Result<(), Error> {
        let idx = channel.idx();
        let timer_sel = regs().ch_conf0(idx).read().timer_sel().bits() as usize;
        let max = 1u32 << self.duty_bits[timer_sel];
        let pct = percent.min(100) as u32;
        let duty = (max * pct) / 100;
        let r = regs();
        r.ch_duty(channel.idx())
            .write(|w| unsafe { w.duty().bits(duty as u32) });
        r.ch_conf0(channel.idx()).modify(|_, w| w.para_up().set_bit());
        Ok(())
    }

    /// Sets the idle level driven when the channel is idle.
    pub fn set_idle_level(&mut self, channel: Channel, high: bool) {
        let r = regs();
        r.ch_conf0(channel.idx()).modify(|_, w| w.idle_lv().bit(high));
        r.ch_conf0(channel.idx()).modify(|_, w| w.para_up().set_bit());
    }
}

impl Drop for Ledc {
    fn drop(&mut self) {
        for pin in self.channel_pin.iter_mut().flatten() {
            release_output_pin(*pin);
        }
        let system = unsafe { pac::SYSTEM::steal() };
        system.perip_clk_en0().modify(|_, w| w.ledc_clk_en().clear_bit());
        IN_USE.store(false, Ordering::Release);
    }
}
