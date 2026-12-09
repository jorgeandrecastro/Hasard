//! General purpose clock input (GPIN) and output (GPOUT) pins.

use core::marker::PhantomData;

use pac::clocks::vals::*;

use super::state::{
    clk_adc_freq, clk_ref_freq, clk_sys_freq, clk_usb_freq, pll_sys_freq, pll_usb_freq, rosc_freq, xosc_freq,
};
use crate::gpio::Flex;
use crate::{Peri, pac};

/// General purpose input clock pin.
pub trait GpinPin: crate::gpio::Pin {
    /// Pin number.
    const NR: usize;
}

macro_rules! impl_gpinpin {
    ($name:ident, $gpin_num:expr) => {
        impl GpinPin for crate::peripherals::$name {
            const NR: usize = $gpin_num;
        }
    };
}

#[cfg(feature = "_rp235x")]
impl_gpinpin!(PIN_12, 0);
#[cfg(feature = "_rp235x")]
impl_gpinpin!(PIN_14, 1);

/// GPCK function select.
#[cfg(feature = "_rp235x")]
const GPCLK_FUNCSEL: u8 = 0x09;

/// General purpose clock input driver.
pub struct Gpin<'d, T: GpinPin> {
    _gpin: Flex<'d>,
    _phantom: PhantomData<T>,
}

impl<'d, T: GpinPin> Gpin<'d, T> {
    /// Create new gpin driver.
    pub fn new(gpin: Peri<'d, T>) -> Self {
        let mut gpin = Flex::new_unconfigured(gpin);
        gpin.set_function(GPCLK_FUNCSEL);
        #[cfg(feature = "_rp235x")]
        gpin.write_pad(|_| {});

        Gpin {
            _gpin: gpin,
            _phantom: PhantomData,
        }
    }
}

/// General purpose clock output pin.
pub trait GpoutPin: crate::gpio::Pin {
    /// Pin number.
    fn number(&self) -> usize;
}

macro_rules! impl_gpoutpin {
    ($name:ident, $gpout_num:expr) => {
        impl GpoutPin for crate::peripherals::$name {
            fn number(&self) -> usize {
                $gpout_num
            }
        }
    };
}

#[cfg(feature = "_rp235x")]
impl_gpoutpin!(PIN_13, 0);
#[cfg(feature = "_rp235x")]
impl_gpoutpin!(PIN_15, 1);

/// Gpout clock source.
#[repr(u8)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum GpoutSrc {
    /// Sys PLL.
    PllSys = ClkGpoutCtrlAuxsrc::ClksrcPllSys as _,
    /// USB PLL.
    PllUsb = ClkGpoutCtrlAuxsrc::ClksrcPllUsb as _,
    /// ROSC.
    Rosc = ClkGpoutCtrlAuxsrc::RoscClksrc as _,
    /// XOSC.
    Xosc = ClkGpoutCtrlAuxsrc::XoscClksrc as _,
    /// LPOSC.
    #[cfg(feature = "_rp235x")]
    Lposc = ClkGpoutCtrlAuxsrc::LposcClksrc as _,
    /// SYS.
    Sys = ClkGpoutCtrlAuxsrc::ClkSys as _,
    /// USB.
    Usb = ClkGpoutCtrlAuxsrc::ClkUsb as _,
    /// ADC.
    Adc = ClkGpoutCtrlAuxsrc::ClkAdc as _,
    /// REF.
    Ref = ClkGpoutCtrlAuxsrc::ClkRef as _,
}

/// General purpose clock output driver.
pub struct Gpout<'d, T: GpoutPin> {
    _pin: Flex<'d>,
    number: u8,
    _phantom: PhantomData<T>,
}

impl<'d, T: GpoutPin> Gpout<'d, T> {
    /// Create new general purpose clock output.
    pub fn new(gpout: Peri<'d, T>) -> Self {
        let number = gpout.number() as u8;
        let mut pin = Flex::new_unconfigured(gpout);
        pin.set_function(GPCLK_FUNCSEL);
        #[cfg(feature = "_rp235x")]
        pin.write_pad(|_| {});

        Self {
            _pin: pin,
            number,
            _phantom: PhantomData,
        }
    }

    fn number(&self) -> usize {
        self.number as usize
    }

    /// Set clock divider.
    #[cfg(feature = "_rp235x")]
    pub fn set_div(&self, int: u16, frac: u16) {
        let c = pac::CLOCKS;
        c.clk_gpout_div(self.number()).write(|w| {
            w.set_int(int);
            w.set_frac(frac);
        });
    }

    /// Set clock source.
    pub fn set_src(&self, src: GpoutSrc) {
        let c = pac::CLOCKS;
        c.clk_gpout_ctrl(self.number()).modify(|w| {
            w.set_auxsrc(ClkGpoutCtrlAuxsrc::from_bits(src as _));
        });
    }

    /// Enable clock.
    pub fn enable(&self) {
        let c = pac::CLOCKS;
        c.clk_gpout_ctrl(self.number()).modify(|w| {
            w.set_enable(true);
        });
    }

    /// Disable clock.
    pub fn disable(&self) {
        let c = pac::CLOCKS;
        c.clk_gpout_ctrl(self.number()).modify(|w| {
            w.set_enable(false);
        });
    }

    /// Clock frequency.
    pub fn get_freq(&self) -> u32 {
        let c = pac::CLOCKS;
        let src = c.clk_gpout_ctrl(self.number()).read().auxsrc();

        let base = match src {
            ClkGpoutCtrlAuxsrc::ClksrcPllSys => pll_sys_freq(),
            ClkGpoutCtrlAuxsrc::ClksrcPllUsb => pll_usb_freq(),
            ClkGpoutCtrlAuxsrc::RoscClksrc => rosc_freq(),
            ClkGpoutCtrlAuxsrc::XoscClksrc => xosc_freq(),
            ClkGpoutCtrlAuxsrc::ClkSys => clk_sys_freq(),
            ClkGpoutCtrlAuxsrc::ClkUsb => clk_usb_freq(),
            ClkGpoutCtrlAuxsrc::ClkAdc => clk_adc_freq(),
            ClkGpoutCtrlAuxsrc::ClkRef => clk_ref_freq(),
            _ => unreachable!(),
        };

        let div = c.clk_gpout_div(self.number()).read();
        let int = if div.int() == 0 { 0xFFFF } else { div.int() } as u64;
        let frac = div.frac() as u64;

        ((base as u64 * 256) / (int * 256 + frac)) as u32
    }
}

impl<'d, T: GpoutPin> Drop for Gpout<'d, T> {
    fn drop(&mut self) {
        self.disable();
    }
}
