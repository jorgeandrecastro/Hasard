//! Basic timer input capture (TIM2/3/4, CH1-4).
//!
//! Default pins (no remap, CH32V203C8T6):
//! - TIM2: PA0(CH1), PA1(CH2), PA2(CH3), PA3(CH4)
//! - TIM3: PA6(CH1), PA7(CH2), PB0(CH3), PB1(CH4)
//! - TIM4: PB6(CH1), PB7(CH2), PB8(CH3), PB9(CH4)

use crate::gpio::Mode;
use crate::pac;
use crate::rcc;
use ch32_metapac::timer::vals::{CcmrInputCcs, FilterValue};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum Channel {
    Ch1 = 0,
    Ch2 = 1,
    Ch3 = 2,
    Ch4 = 3,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Edge {
    Rising,
    Falling,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Config {
    /// Timer clock (Hz). Usually PCLK (8 MHz HSI default) * APB multiplier.
    pub timer_clock_hz: u32,
    /// Counter tick frequency (Hz), used to derive PSC.
    pub tick_hz: u32,
}

impl Config {
    pub const fn new(timer_clock_hz: u32, tick_hz: u32) -> Self {
        Self { timer_clock_hz, tick_hz }
    }
}

fn calc_psc(timer_clock_hz: u32, tick_hz: u32) -> u16 {
    let tick = if tick_hz == 0 { 1 } else { tick_hz };
    let psc = (timer_clock_hz / tick).saturating_sub(1);
    psc.min(0xFFFF) as u16
}

macro_rules! impl_capture_gptm {
    ($name:ident, $tim:ident, $regs:ty, $enable:ident) => {
        pub struct $name {
            regs: $regs,
        }
        impl $name {
            /// Free-running counter (ARR=0xFFFF) with input capture on selected channel.
            pub fn new(ch: Channel, edge: Edge, config: Config) -> Self {
                rcc::$enable();
                let regs = pac::$tim;
                let psc = calc_psc(config.timer_clock_hz, config.tick_hz);
                regs.ctlr1().modify(|v| { v.set_cen(false); v.set_arpe(false); });
                regs.psc().write_value(psc);
                regs.atrlr().write_value(0xFFFF);
                regs.cnt().write_value(0);

                let n = ch as usize;
                // direct mapping: ICn -> TIn (value 1 in this PAC naming)
                let ccs = CcmrInputCcs::TI4;
                match n {
                    0 | 1 => regs.chctlr_input(0).modify(|v| { v.set_ccs(n % 2, ccs); v.set_icpsc(n % 2, 0); v.set_icf(n % 2, FilterValue::NOFILTER); }),
                    _ => regs.chctlr_input(1).modify(|v| { v.set_ccs(n % 2, ccs); v.set_icpsc(n % 2, 0); v.set_icf(n % 2, FilterValue::NOFILTER); }),
                }
                regs.ccer().modify(|v| {
                    v.set_cce(n, false);
                    v.set_ccp(n, matches!(edge, Edge::Falling));
                    v.set_cce(n, true);
                });
                regs.swevgr().modify(|v| v.set_ug(true));
                regs.ctlr1().modify(|v| v.set_cen(true));
                Self { regs }
            }

            /// Captured value (CCR) for channel.
            pub fn capture(&self, ch: Channel) -> u16 {
                self.regs.chcvr(ch as usize).read()
            }

            /// Counter value.
            pub fn counter(&self) -> u16 {
                self.regs.cnt().read()
            }

            /// True if capture event flag is set.
            pub fn is_captured(&self, ch: Channel) -> bool {
                let n = ch as usize;
                let sr = self.regs.intfr().read();
                match n { 0 => sr.ccif(0), 1 => sr.ccif(1), 2 => sr.ccif(2), _ => sr.ccif(3) }
            }

            /// Clear capture event flag.
            pub fn clear_capture(&self, ch: Channel) {
                let n = ch as usize;
                self.regs.intfr().modify(|v| match n { 0 => v.set_ccif(0, false), 1 => v.set_ccif(1, false), 2 => v.set_ccif(2, false), _ => v.set_ccif(3, false) });
            }

            /// Wait for capture and return CCR (blocking, polling).
            pub fn wait_capture(&self, ch: Channel) -> u16 {
                while !self.is_captured(ch) {}
                let v = self.capture(ch);
                self.clear_capture(ch);
                v
            }
        }
    };
}

impl_capture_gptm!(CaptureTim2, TIM2, pac::timer::Gptm, enable_tim2);
impl_capture_gptm!(CaptureTim3, TIM3, pac::timer::Gptm, enable_tim3);
impl_capture_gptm!(CaptureTim4, TIM4, pac::timer::Gptm, enable_tim4);

/// Configure a pin as floating input for timer capture.
pub fn configure_pin<const P: u8, const N: u8>(pin: &mut crate::gpio::Pin<P, N>) {
    pin.configure(Mode::Input(crate::gpio::Pull::None));
}
