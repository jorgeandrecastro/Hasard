//! Minimal PWM support (BK7238 PWM groups 0..2, 26 MHz clock).
//!
//! Bring-up API validated on XH-WB3S (BK7238): mode 1, waveform
//! `t1=0, t2=duty_ticks, t3=0, t4=period_ticks`, prescaler 25 (1 MHz) and
//! period 1000 gives a 1 kHz fade on external LEDs.
//!
//! Confirmed pin mapping (XH-WB3S datasheet + hardware validation):
//! - P6  PWM0 -> func 1, group 0 / CH0
//! - P7  PWM1 -> func 0, group 0 / CH1
//! - P8  PWM2 -> func 0, group 1 / CH0
//! - P9  PWM3 -> func 0, group 1 / CH1
//! Other pins/channels/modes are unconfirmed.

use crate::pac;

pub const PWM_CLOCK_HZ: u32 = 26_000_000;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Channel {
    Ch0,
    Ch1,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Group {
    Pwm0,
    Pwm1,
    Pwm2,
}

pub struct Pwm {
    regs: pac::Pwm,
    group: Group,
}

impl Pwm {
    pub fn new(pwm: pac::Pwm, icu: &pac::Icu, group: Group) -> Self {
        icu.peri_clk_pwd().modify(|_, w| {
            w.pwd_pwm0_clk().clear_bit();
            w.pwd_pwm1_clk().clear_bit();
            w.pwd_pwm2_clk().clear_bit();
            w
        });
        icu.pwm_clk_mux().modify(|_, w| unsafe { w.pwm_clk_mux().bits(0) });
        Self { regs: pwm, group }
    }

    pub fn set_prescaler(&self, div: u8) {
        match self.group {
            Group::Pwm0 => self.regs.pwm0_ctrl().modify(|_, w| unsafe { w.pwm_pre_div().bits(div) }),
            Group::Pwm1 => self.regs.pwm1_ctrl().modify(|_, w| unsafe { w.pwm_pre_div().bits(div) }),
            Group::Pwm2 => self.regs.pwm2_ctrl().modify(|_, w| unsafe { w.pwm_pre_div().bits(div) }),
        };
    }

    /// Raw timing configuration. Register semantics are hardware-specific.
    pub fn configure_raw(&self, ch: Channel, t1: u32, t2: u32, t3: u32, t4: u32) {
        match (self.group, ch) {
            (Group::Pwm0, Channel::Ch0) => {
                self.regs.pwm0_pwm0_t1().write(|w| unsafe { w.bits(t1) });
                self.regs.pwm0_pwm0_t2().write(|w| unsafe { w.bits(t2) });
                self.regs.pwm0_pwm0_t3().write(|w| unsafe { w.bits(t3) });
                self.regs.pwm0_pwm0_t4().write(|w| unsafe { w.bits(t4) });
            }
            (Group::Pwm0, Channel::Ch1) => {
                self.regs.pwm0_pwm1_t1().write(|w| unsafe { w.bits(t1) });
                self.regs.pwm0_pwm1_t2().write(|w| unsafe { w.bits(t2) });
                self.regs.pwm0_pwm1_t3().write(|w| unsafe { w.bits(t3) });
                self.regs.pwm0_pwm1_t4().write(|w| unsafe { w.bits(t4) });
            }
            (Group::Pwm1, Channel::Ch0) => {
                self.regs.pwm1_pwm0_t1().write(|w| unsafe { w.bits(t1) });
                self.regs.pwm1_pwm0_t2().write(|w| unsafe { w.bits(t2) });
                self.regs.pwm1_pwm0_t3().write(|w| unsafe { w.bits(t3) });
                self.regs.pwm1_pwm0_t4().write(|w| unsafe { w.bits(t4) });
            }
            (Group::Pwm1, Channel::Ch1) => {
                self.regs.pwm1_pwm1_t1().write(|w| unsafe { w.bits(t1) });
                self.regs.pwm1_pwm1_t2().write(|w| unsafe { w.bits(t2) });
                self.regs.pwm1_pwm1_t3().write(|w| unsafe { w.bits(t3) });
                self.regs.pwm1_pwm1_t4().write(|w| unsafe { w.bits(t4) });
            }
            (Group::Pwm2, Channel::Ch0) => {
                self.regs.pwm2_pwm0_t1().write(|w| unsafe { w.bits(t1) });
                self.regs.pwm2_pwm0_t2().write(|w| unsafe { w.bits(t2) });
                self.regs.pwm2_pwm0_t3().write(|w| unsafe { w.bits(t3) });
                self.regs.pwm2_pwm0_t4().write(|w| unsafe { w.bits(t4) });
            }
            (Group::Pwm2, Channel::Ch1) => {
                self.regs.pwm2_pwm1_t1().write(|w| unsafe { w.bits(t1) });
                self.regs.pwm2_pwm1_t2().write(|w| unsafe { w.bits(t2) });
                self.regs.pwm2_pwm1_t3().write(|w| unsafe { w.bits(t3) });
                self.regs.pwm2_pwm1_t4().write(|w| unsafe { w.bits(t4) });
            }
        }
    }

    /// Convenience duty setter validated on XH-WB3S (mode 1, t1=0,t2=d,t3=0,t4=period).
    pub fn set_duty_ticks(&self, ch: Channel, duty: u32, period: u32) {
        let duty = duty.min(period);
        self.configure_raw(ch, 0, duty, 0, period);
        self.set_mode(ch, 1);
        self.enable(ch);
    }

    pub fn set_mode(&self, ch: Channel, mode: u8) {
        match (self.group, ch) {
            (Group::Pwm0, Channel::Ch0) => self.regs.pwm0_ctrl().modify(|_, w| { unsafe { w.mode0().bits(mode & 7); } w }),
            (Group::Pwm0, Channel::Ch1) => self.regs.pwm0_ctrl().modify(|_, w| { unsafe { w.mode1().bits(mode & 7); } w }),
            (Group::Pwm1, Channel::Ch0) => self.regs.pwm1_ctrl().modify(|_, w| { unsafe { w.mode0().bits(mode & 7); } w }),
            (Group::Pwm1, Channel::Ch1) => self.regs.pwm1_ctrl().modify(|_, w| { unsafe { w.mode1().bits(mode & 7); } w }),
            (Group::Pwm2, Channel::Ch0) => self.regs.pwm2_ctrl().modify(|_, w| { unsafe { w.mode0().bits(mode & 7); } w }),
            (Group::Pwm2, Channel::Ch1) => self.regs.pwm2_ctrl().modify(|_, w| { unsafe { w.mode1().bits(mode & 7); } w }),
        };
    }

    pub fn enable(&self, ch: Channel) {
        match (self.group, ch) {
            (Group::Pwm0, Channel::Ch0) => self.regs.pwm0_ctrl().modify(|_, w| { w.pwm_stop0().clear_bit(); w.pwm_enable0().set_bit(); w.pwm_cfg_updata0().set_bit(); w }),
            (Group::Pwm0, Channel::Ch1) => self.regs.pwm0_ctrl().modify(|_, w| { w.pwm_stop1().clear_bit(); w.pwm_enable1().set_bit(); w.pwm_cfg_updata1().set_bit(); w }),
            (Group::Pwm1, Channel::Ch0) => self.regs.pwm1_ctrl().modify(|_, w| { w.pwm_stop0().clear_bit(); w.pwm_enable0().set_bit(); w.pwm_cfg_updata0().set_bit(); w }),
            (Group::Pwm1, Channel::Ch1) => self.regs.pwm1_ctrl().modify(|_, w| { w.pwm_stop1().clear_bit(); w.pwm_enable1().set_bit(); w.pwm_cfg_updata1().set_bit(); w }),
            (Group::Pwm2, Channel::Ch0) => self.regs.pwm2_ctrl().modify(|_, w| { w.pwm_stop0().clear_bit(); w.pwm_enable0().set_bit(); w.pwm_cfg_updata0().set_bit(); w }),
            (Group::Pwm2, Channel::Ch1) => self.regs.pwm2_ctrl().modify(|_, w| { w.pwm_stop1().clear_bit(); w.pwm_enable1().set_bit(); w.pwm_cfg_updata1().set_bit(); w }),
        };
    }

    pub fn disable(&self, ch: Channel) {
        match (self.group, ch) {
            (Group::Pwm0, Channel::Ch0) => self.regs.pwm0_ctrl().modify(|_, w| { w.pwm_enable0().clear_bit(); w.pwm_cfg_updata0().set_bit(); w }),
            (Group::Pwm0, Channel::Ch1) => self.regs.pwm0_ctrl().modify(|_, w| { w.pwm_enable1().clear_bit(); w.pwm_cfg_updata1().set_bit(); w }),
            (Group::Pwm1, Channel::Ch0) => self.regs.pwm1_ctrl().modify(|_, w| { w.pwm_enable0().clear_bit(); w.pwm_cfg_updata0().set_bit(); w }),
            (Group::Pwm1, Channel::Ch1) => self.regs.pwm1_ctrl().modify(|_, w| { w.pwm_enable1().clear_bit(); w.pwm_cfg_updata1().set_bit(); w }),
            (Group::Pwm2, Channel::Ch0) => self.regs.pwm2_ctrl().modify(|_, w| { w.pwm_enable0().clear_bit(); w.pwm_cfg_updata0().set_bit(); w }),
            (Group::Pwm2, Channel::Ch1) => self.regs.pwm2_ctrl().modify(|_, w| { w.pwm_enable1().clear_bit(); w.pwm_cfg_updata1().set_bit(); w }),
        };
    }

    pub fn disable_all(pwm: &pac::Pwm) {
        pwm.pwm0_ctrl().modify(|_, w| { w.pwm_enable0().clear_bit(); w.pwm_enable1().clear_bit(); w.pwm_cfg_updata0().set_bit(); w.pwm_cfg_updata1().set_bit(); w });
        pwm.pwm1_ctrl().modify(|_, w| { w.pwm_enable0().clear_bit(); w.pwm_enable1().clear_bit(); w.pwm_cfg_updata0().set_bit(); w.pwm_cfg_updata1().set_bit(); w });
        pwm.pwm2_ctrl().modify(|_, w| { w.pwm_enable0().clear_bit(); w.pwm_enable1().clear_bit(); w.pwm_cfg_updata0().set_bit(); w.pwm_cfg_updata1().set_bit(); w });
    }
}
