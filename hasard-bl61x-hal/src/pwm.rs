//! PWM driver for the BL616 (PWM v2, MC0).
//!
//! Simple single-channel output: configures period + duty and routes the
//! positive PWM output to a GPIO pad (function PWM0). Suitable for servo
//! control and LED dimming.
//!
//! Use a free GPIO pad; on the BL616DK, GPIO17 is reserved by CAM/I2S in the
//! SDK board config, so prefer an exposed pad such as GPIO11/GPIO12.

use crate::pac;

/// PWM clock source selection (matches SDK `PWM_CLK_SOURCE`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum ClockSource {
    /// XCLK.
    Xclk = 0,
    /// 32 kHz clock (convenient for low-frequency servo signals).
    K32 = 2,
}

/// PWM channel (0..=3).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum Channel {
    Ch0 = 0,
    Ch1 = 1,
    Ch2 = 2,
    Ch3 = 3,
}

/// PWM v2 configuration.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Config {
    /// Clock source.
    pub source: ClockSource,
    /// Clock divider (0 means 1 in hardware terms used by SDK).
    pub divider: u16,
    /// Period in ticks.
    pub period: u16,
}

impl Config {
    /// 50 Hz servo frame from the 32 kHz clock.
    /// Counter clock = 32000 / divider Hz, period ticks = counter / 50.
    /// divider=1, period=640 => 50 Hz (20 ms), 1 tick = 31.25 us.
    /// 1.0 ms = 32 ticks, 1.5 ms = 48 ticks, 2.0 ms = 64 ticks.
    pub const fn servo_50hz() -> Self {
        Self {
            source: ClockSource::K32,
            divider: 1,
            period: 640,
        }
    }
}

/// PWM v2 handle (MC0).
pub struct Pwm {
    pwm: pac::Pwm,
}

impl Pwm {
    /// Takes PWM peripheral and configures MC0 clock/period.
    pub fn new(pwm: pac::Pwm, glb: &pac::Glb, config: Config) -> Self {
        glb.cgen_cfg1().modify(|_, w| w.cgen_s1a_pwm().set_bit());
        let this = Self { pwm };
        this.configure(config);
        this
    }

    fn configure(&self, config: Config) {
        let p = &self.pwm;
        p.pwm_mc0_config0().modify(|_, w| w.pwm_stop_en().set_bit());
        // wait for stop
        while p.pwm_mc0_config0().read().pwm_sts_stop().bit_is_clear() {}

        p.pwm_mc0_config0().modify(|_, w| unsafe {
            w.pwm_reg_clk_sel().bits(config.source as u8);
            w.pwm_clk_div().bits(config.divider);
            w
        });
        p.pwm_mc0_period()
            .modify(|_, w| unsafe { w.pwm_period().bits(config.period) });
    }

    /// Sets duty as low/high threshold ticks (SDK style): duty = (high-low)/period.
    pub fn set_threshold(&mut self, ch: Channel, low: u16, high: u16) {
        let value = ((high as u32) << 16) | (low as u32);
        match ch {
            Channel::Ch0 => {
                self.pwm.pwm_mc0_ch0_thre().write(|w| unsafe { w.bits(value) });
            }
            Channel::Ch1 => {
                self.pwm.pwm_mc0_ch1_thre().write(|w| unsafe { w.bits(value) });
            }
            Channel::Ch2 => {
                self.pwm.pwm_mc0_ch2_thre().write(|w| unsafe { w.bits(value) });
            }
            Channel::Ch3 => {
                self.pwm.pwm_mc0_ch3_thre().write(|w| unsafe { w.bits(value) });
            }
        }
    }

    /// Sets duty in percent (0..=100).
    pub fn set_duty_percent(&mut self, ch: Channel, percent: u8) {
        let period = self.pwm.pwm_mc0_period().read().pwm_period().bits();
        let pct = percent.min(100) as u32;
        let high = ((period as u32) * pct / 100) as u16;
        self.set_threshold(ch, 0, high);
    }

    /// Sets pulse width in microseconds (assumes `Config::servo_50hz()`: 1 tick = 31.25 us).
    pub fn set_pulse_us(&mut self, ch: Channel, us: u16) {
        let ticks = ((us as u32) * 32 / 1000) as u16;
        self.set_threshold(ch, 0, ticks);
    }

    /// Routes the positive PWM output of `ch` to `pin` (GPIO function PWM0)
    /// and enables the positive channel with active-high polarity.
    pub fn enable_positive(&mut self, ch: Channel, pin: u8) {
        crate::gpio::configure_peripheral(pin, 16); // GPIO_FUNC_PWM0
        let shift = (ch as u8) * 4;
        let ppl_shift = 16 + (ch as u8) * 2;
        self.pwm.pwm_mc0_config1().modify(|r, w| unsafe {
            let mut v = r.bits();
            v |= 1u32 << shift; // PEN (positive enable)
            v |= 1u32 << ppl_shift; // PPL active high
            w.bits(v)
        });
    }

    /// Returns configured period ticks.
    pub fn period(&self) -> u16 {
        self.pwm.pwm_mc0_period().read().pwm_period().bits()
    }

    /// Starts the PWM counter.
    pub fn start(&mut self) {
        self.pwm.pwm_mc0_config0().modify(|_, w| w.pwm_stop_en().clear_bit());
    }

    /// Stops the PWM counter.
    pub fn stop(&mut self) {
        self.pwm.pwm_mc0_config0().modify(|_, w| w.pwm_stop_en().set_bit());
    }
}
