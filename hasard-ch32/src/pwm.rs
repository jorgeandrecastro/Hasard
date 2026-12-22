//! Basic PWM output for CH32V203 (TIM1/2/3/4, 4 channels).
//!
//! Provides simple duty-cycle PWM (edge-aligned, upcounting, PWM mode 1).
//! Default pins (no remap, CH32V203C8T6):
//! - TIM1: PA8(CH1), PA9(CH2), PA10(CH3), PA11(CH4) (advanced, MOE set)
//! - TIM2: PA0(CH1), PA1(CH2), PA2(CH3), PA3(CH4)
//! - TIM3: PA6(CH1), PA7(CH2), PB0(CH3), PB1(CH4)
//! - TIM4: PB6(CH1), PB7(CH2), PB8(CH3), PB9(CH4)

use crate::gpio::{Mode, Speed};
use crate::pac;
use crate::rcc;
use ch32_metapac::timer::vals::Ocm;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum Channel {
    Ch1 = 0,
    Ch2 = 1,
    Ch3 = 2,
    Ch4 = 3,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Config {
    /// Timer clock (Hz). Usually PCLK (8 MHz HSI default) * APB multiplier.
    pub timer_clock_hz: u32,
    /// PWM frequency in Hz.
    pub frequency_hz: u32,
}

impl Config {
    pub const fn new(timer_clock_hz: u32, frequency_hz: u32) -> Self {
        Self { timer_clock_hz, frequency_hz }
    }
}

fn calc_psc_arr(timer_clock_hz: u32, frequency_hz: u32) -> (u16, u16) {
    let freq = if frequency_hz == 0 { 1 } else { frequency_hz };
    // target ticks per period = timer_clock / freq
    let ticks = (timer_clock_hz / freq).max(1);
    // choose prescaler so arr fits in u16
    let psc = ((ticks - 1) / 65536) as u32;
    let arr = (ticks / (psc + 1)).max(2) - 1;
    (psc.min(0xFFFF) as u16, arr.min(0xFFFF) as u16)
}

macro_rules! impl_pwm_common {
    ($name:ident, $regs:ty) => {
        impl $name {
            /// Enable channel output (active high). Configure the pin as AF push-pull before calling.
            pub fn enable(&mut self, ch: Channel) {
                let n = ch as usize;
                self.regs.ccer().modify(|v| {
                    v.set_ccp(n, false);
                    v.set_cce(n, true);
                });
            }
            /// Disable channel output.
            pub fn disable(&mut self, ch: Channel) {
                let n = ch as usize;
                self.regs.ccer().modify(|v| v.set_cce(n, false));
            }
            /// Set duty cycle 0..=100 percent.
            pub fn set_duty_percent(&mut self, ch: Channel, percent: u8) {
                let pct = percent.min(100) as u32;
                let ccr = ((self.arr as u32 + 1) * pct / 100) as u16;
                self.regs.chcvr(ch as usize).write_value(ccr);
            }
            /// Set raw compare value (0..=arr).
            pub fn set_duty_raw(&mut self, ch: Channel, ccr: u16) {
                self.regs.chcvr(ch as usize).write_value(ccr.min(self.arr));
            }
            pub fn max_duty(&self) -> u16 { self.arr }
            /// Set pulse width in microseconds (assumes 50 Hz / 20 ms period).
            pub fn set_pulse_us(&mut self, ch: Channel, us: u16) {
                let period_us: u32 = 20_000;
                let ccr = ((self.arr as u32 + 1) * (us as u32) / period_us) as u16;
                self.regs.chcvr(ch as usize).write_value(ccr.min(self.arr));
            }
        }
    };
}

macro_rules! impl_pwm_advanced {
    ($name:ident, $tim:ident, $regs:ty, $enable:ident) => {
        pub struct $name { regs: $regs, arr: u16 }
        impl $name {
            pub fn new(config: Config) -> Self {
                rcc::$enable();
                let regs = pac::$tim;
                let (psc, arr) = calc_psc_arr(config.timer_clock_hz, config.frequency_hz);
                regs.ctlr1().modify(|v| { v.set_cen(false); v.set_arpe(true); });
                regs.psc().write_value(psc);
                regs.atrlr().write_value(arr);
                regs.cnt().write_value(0);
                regs.chctlr_output(0).modify(|v| { v.set_ocm(0,Ocm::PWMMODE1); v.set_ocpe(0,true); v.set_ocm(1,Ocm::PWMMODE1); v.set_ocpe(1,true); });
                regs.chctlr_output(1).modify(|v| { v.set_ocm(0,Ocm::PWMMODE1); v.set_ocpe(0,true); v.set_ocm(1,Ocm::PWMMODE1); v.set_ocpe(1,true); });
                regs.chcvr(0).write_value(0); regs.chcvr(1).write_value(0); regs.chcvr(2).write_value(0); regs.chcvr(3).write_value(0);
                regs.swevgr().modify(|v| v.set_ug(true));
                regs.bdtr().modify(|v| v.set_moe(true));
                regs.ctlr1().modify(|v| v.set_cen(true));
                Self { regs, arr }
            }
        }
        impl_pwm_common!($name, $regs);
    };
}

macro_rules! impl_pwm_gptm {
    ($name:ident, $tim:ident, $regs:ty, $enable:ident) => {
        pub struct $name { regs: $regs, arr: u16 }
        impl $name {
            pub fn new(config: Config) -> Self {
                rcc::$enable();
                let regs = pac::$tim;
                let (psc, arr) = calc_psc_arr(config.timer_clock_hz, config.frequency_hz);
                regs.ctlr1().modify(|v| { v.set_cen(false); v.set_arpe(true); });
                regs.psc().write_value(psc);
                regs.atrlr().write_value(arr);
                regs.cnt().write_value(0);
                regs.chctlr_output(0).modify(|v| { v.set_ocm(0,Ocm::PWMMODE1); v.set_ocpe(0,true); v.set_ocm(1,Ocm::PWMMODE1); v.set_ocpe(1,true); });
                regs.chctlr_output(1).modify(|v| { v.set_ocm(0,Ocm::PWMMODE1); v.set_ocpe(0,true); v.set_ocm(1,Ocm::PWMMODE1); v.set_ocpe(1,true); });
                regs.chcvr(0).write_value(0); regs.chcvr(1).write_value(0); regs.chcvr(2).write_value(0); regs.chcvr(3).write_value(0);
                regs.swevgr().modify(|v| v.set_ug(true));
                regs.ctlr1().modify(|v| v.set_cen(true));
                Self { regs, arr }
            }
        }
        impl_pwm_common!($name, $regs);
    };
}

impl_pwm_advanced!(PwmTim1, TIM1, pac::timer::Adtm, enable_tim1);
impl_pwm_gptm!(PwmTim2, TIM2, pac::timer::Gptm, enable_tim2);
impl_pwm_gptm!(PwmTim3, TIM3, pac::timer::Gptm, enable_tim3);
impl_pwm_gptm!(PwmTim4, TIM4, pac::timer::Gptm, enable_tim4);

/// Configure a pin for timer alternate-function push-pull output (50MHz).
pub fn configure_pin<const P: u8, const N: u8>(pin: &mut crate::gpio::Pin<P, N>) {
    pin.configure(Mode::AlternatePushPull(Speed::Mhz50));
}
