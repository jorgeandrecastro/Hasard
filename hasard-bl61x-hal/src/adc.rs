//! GPADC one-shot driver for the BL616 (AON GPADC + GPIP FIFO).
//!
//! Blocking single-channel reads. Configure the pin as analog first
//! ([`configure_analog_pin`]), then read raw or millivolt values.
//! Multichannel: call [`Adc::read_raw`] / [`Adc::read_mv`] per channel
//! (sequential one-shot). No scan/DMA and no eFuse offset trim.

use crate::pac;

const GPIP_GPADC_FIFO_CLR: u32 = 1 << 1;
const GPIP_GPADC_FIFO_NE: u32 = 1 << 2;
const GPIP_GPADC_RDY_CLR: u32 = 1 << 8;
const GPIP_GPADC_FIFO_OVERRUN_CLR: u32 = 1 << 9;
const GPIP_GPADC_FIFO_UNDERRUN_CLR: u32 = 1 << 10;
const GPIP_GPADC_RDY_MASK: u32 = 1 << 12;
const GPIP_GPADC_FIFO_OVERRUN_MASK: u32 = 1 << 13;
const GPIP_GPADC_FIFO_UNDERRUN_MASK: u32 = 1 << 14;
const GPIP_GPADC_FIFO_DATA_COUNT_SHIFT: u32 = 16;
const GPIP_GPADC_FIFO_DATA_COUNT_MASK: u32 = 0x3f << GPIP_GPADC_FIFO_DATA_COUNT_SHIFT;

/// ADC channels (BL616 GPADC). GPIO mapping on BL616DK:
/// CH0=GPIO20, CH1=GPIO19, CH2=GPIO2, CH3=GPIO3, CH4=GPIO14, CH5=GPIO13,
/// CH6=GPIO12, CH7=GPIO10, CH8=GPIO1, CH9=GPIO0, CH10=GPIO27.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum Channel {
    Ch0 = 0,
    Ch1 = 1,
    Ch2 = 2,
    Ch3 = 3,
    Ch4 = 4,
    Ch5 = 5,
    Ch6 = 6,
    Ch7 = 7,
    Ch8 = 8,
    Ch9 = 9,
    Ch10 = 10,
    Gnd = 23,
}

impl Channel {
    /// ADC channel for a BL616DK GPIO, if mapped.
    pub const fn from_gpio(pin: u8) -> Option<Self> {
        match pin {
            20 => Some(Self::Ch0),
            19 => Some(Self::Ch1),
            2 => Some(Self::Ch2),
            3 => Some(Self::Ch3),
            14 => Some(Self::Ch4),
            13 => Some(Self::Ch5),
            12 => Some(Self::Ch6),
            10 => Some(Self::Ch7),
            1 => Some(Self::Ch8),
            0 => Some(Self::Ch9),
            27 => Some(Self::Ch10),
            _ => None,
        }
    }
}

/// ADC reference voltage.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Vref {
    /// 3.2V (VDDA). Do not exceed VDDA on the pin.
    V3p2,
    /// 2.0V internal reference.
    V2p0,
}

impl Vref {
    fn mv(self) -> u32 {
        match self {
            Self::V3p2 => 3200,
            Self::V2p0 => 2000,
        }
    }
    fn sel_bit(self) -> bool {
        matches!(self, Self::V2p0)
    }
}

/// ADC result resolution / raw format.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Resolution {
    /// 12-bit (raw shifted to 12-bit range in SDK parsing).
    B12,
    /// 14-bit.
    B14,
    /// 16-bit.
    B16,
}

impl Resolution {
    fn bits(self) -> u8 {
        match self {
            Self::B12 => 0,
            Self::B14 => 2,
            Self::B16 => 4,
        }
    }
    fn scale(self) -> u32 {
        match self {
            Self::B12 => 4096,
            Self::B14 => 16384,
            Self::B16 => 65536,
        }
    }
}

/// ADC configuration.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Config {
    pub vref: Vref,
    pub resolution: Resolution,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            vref: Vref::V2p0,
            resolution: Resolution::B12,
        }
    }
}

/// GPADC handle.
pub struct Adc {
    gpip: pac::Gpip,
    aon: pac::Aon,
    config: Config,
}

impl Adc {
    /// Initializes GPADC for single-ended one-shot conversions (default 2.0V ref, 12b).
    pub fn new(gpip: pac::Gpip, aon: pac::Aon) -> Self {
        Self::with_config(gpip, aon, Config::default())
    }

    /// Initializes GPADC with the given config.
    pub fn with_config(gpip: pac::Gpip, aon: pac::Aon, config: Config) -> Self {
        let adc = Self { gpip, aon, config };
        adc.init();
        adc
    }

    fn init(&self) {
        let a = &self.aon;
        let glb = unsafe { &*pac::Glb::ptr() };

        // enable ADC analog clock (xclk path): div=32, sel=xclk(1), div_en=1
        glb.adc_cfg0().modify(|_, w| unsafe {
            w.gpadc_32m_clk_div().bits(32);
            w.gpadc_32m_clk_sel().set_bit(); // 1 = xclk
            w.gpadc_32m_div_en().clear_bit();
            w
        });
        glb.adc_cfg0().modify(|_, w| w.gpadc_32m_div_en().set_bit());

        // disable then enable
        a.gpadc_reg_cmd().modify(|_, w| w.gpadc_global_en().clear_bit());
        a.gpadc_reg_cmd().modify(|_, w| w.gpadc_global_en().set_bit());

        // soft reset pulse
        a.gpadc_reg_cmd().modify(|_, w| w.gpadc_soft_rst().set_bit());
        for _ in 0..8 {
            cortex_m_like_nop();
        }
        a.gpadc_reg_cmd().modify(|_, w| w.gpadc_soft_rst().clear_bit());
        for _ in 0..64 {
            cortex_m_like_nop();
        }
        a.gpadc_reg_cmd().modify(|_, w| w.gpadc_global_en().set_bit());

        // config1: v18_sel=2, v11_sel=1, clk_div_ratio=32
        let res = self.config.resolution.bits();
        a.gpadc_reg_config1().write(|w| unsafe {
            w.gpadc_v18_sel().bits(2);
            w.gpadc_v11_sel().bits(1);
            w.gpadc_clk_div_ratio().bits(3); // /32
            w.gpadc_res_sel().bits(res);
            w
        });

        // config2: dly_sel=2, chop_mode=2, pga1=1, pga2=1, pga_en, os_cal=8, pga_vcm=1
        let vref_2v = self.config.vref.sel_bit();
        a.gpadc_reg_config2().write(|w| unsafe {
            w.gpadc_dly_sel().bits(2);
            w.gpadc_chop_mode().bits(2);
            w.gpadc_pga1_gain().bits(1);
            w.gpadc_pga2_gain().bits(1);
            w.gpadc_pga_en().set_bit();
            w.gpadc_pga_os_cal().bits(8);
            w.gpadc_pga_vcm().bits(1);
            w.gpadc_vref_sel().bit(vref_2v);
            w
        });

        // cmd: single-ended negative to GND
        a.gpadc_reg_cmd().modify(|_, w| {
            w.gpadc_mic2_diff().set_bit();
            w.gpadc_neg_gnd().set_bit();
            w
        });

        // clear calibration offset
        a.gpadc_reg_define()
            .modify(|r, w| unsafe { w.bits(r.bits() & !0xffff) });

        // clear GPIP status/fifo
        self.gpip.gpadc_config().modify(|r, w| unsafe {
            let mut v = r.bits();
            v |= GPIP_GPADC_RDY_MASK
                | GPIP_GPADC_FIFO_OVERRUN_MASK
                | GPIP_GPADC_FIFO_UNDERRUN_MASK
                | GPIP_GPADC_RDY_CLR
                | GPIP_GPADC_FIFO_OVERRUN_CLR
                | GPIP_GPADC_FIFO_UNDERRUN_CLR
                | GPIP_GPADC_FIFO_CLR;
            v &= !(0x3 << 22); // fifo_thl = 0
            w.bits(v)
        });
        self.gpip.gpadc_config().modify(|r, w| unsafe {
            let mut v = r.bits();
            v &= !(GPIP_GPADC_RDY_CLR
                | GPIP_GPADC_FIFO_OVERRUN_CLR
                | GPIP_GPADC_FIFO_UNDERRUN_CLR
                | GPIP_GPADC_FIFO_CLR);
            w.bits(v)
        });

        a.gpadc_reg_isr().modify(|_, w| {
            w.gpadc_neg_satur_mask().set_bit();
            w.gpadc_pos_satur_mask().set_bit();
            w
        });
    }

    /// Blocking one-shot read of `channel` against GND. Returns raw 16-bit FIFO value.
    pub fn read_raw(&mut self, channel: Channel) -> u16 {
        self.read_raw_count(channel).0
    }

    /// Blocking one-shot read converted to millivolts (saturated to Vref).
    /// No eFuse offset/gain trim is applied.
    pub fn read_mv(&mut self, channel: Channel) -> u32 {
        let raw = self.read_raw(channel) as u32;
        let scale = self.config.resolution.scale();
        let value = match self.config.resolution {
            Resolution::B12 => raw >> 4,
            Resolution::B14 => raw >> 2,
            Resolution::B16 => raw,
        };
        (value.min(scale - 1) * self.config.vref.mv()) / scale
    }

    /// Blocking one-shot read; returns (raw, fifo_count_seen).
    pub fn read_raw_count(&mut self, channel: Channel) -> (u16, u8) {
        let a = &self.aon;
        // single conversion, no scan
        a.gpadc_reg_config1().modify(|_, w| {
            w.gpadc_cont_conv_en().clear_bit();
            w.gpadc_scan_en().clear_bit();
            w.gpadc_clk_ana_inv().clear_bit();
            w
        });
        a.gpadc_reg_cmd().modify(|_, w| unsafe {
            w.gpadc_pos_sel().bits(channel as u8);
            w.gpadc_neg_sel().bits(Channel::Gnd as u8);
            w.gpadc_neg_gnd().set_bit();
            w
        });

        // clear fifo (pulse)
        self.gpip
            .gpadc_config()
            .modify(|r, w| unsafe { w.bits(r.bits() | GPIP_GPADC_FIFO_CLR) });
        self.gpip
            .gpadc_config()
            .modify(|r, w| unsafe { w.bits(r.bits() & !GPIP_GPADC_FIFO_CLR) });

        // start: low -> delay -> high (SDK sequence)
        a.gpadc_reg_cmd().modify(|_, w| w.gpadc_conv_start().clear_bit());
        for _ in 0..800 {
            cortex_m_like_nop();
        }
        a.gpadc_reg_cmd().modify(|_, w| w.gpadc_conv_start().set_bit());

        // wait for data
        let mut spins: u32 = 0;
        let mut count: u8;
        loop {
            let cfg = self.gpip.gpadc_config().read().bits();
            count = (((cfg & GPIP_GPADC_FIFO_DATA_COUNT_MASK) >> GPIP_GPADC_FIFO_DATA_COUNT_SHIFT) & 0x3f) as u8;
            if (cfg & GPIP_GPADC_FIFO_NE) != 0 || count > 0 {
                break;
            }
            cortex_m_like_nop();
            spins = spins.wrapping_add(1);
            if spins > 4_000_000 {
                a.gpadc_reg_cmd().modify(|_, w| w.gpadc_conv_start().clear_bit());
                return (0xFFFF, count);
            }
        }
        let raw = self.gpip.gpadc_dma_read().read().bits();
        // stop / clear ready
        a.gpadc_reg_cmd().modify(|_, w| w.gpadc_conv_start().clear_bit());
        self.gpip
            .gpadc_config()
            .modify(|r, w| unsafe { w.bits(r.bits() | GPIP_GPADC_RDY_CLR) });
        self.gpip
            .gpadc_config()
            .modify(|r, w| unsafe { w.bits(r.bits() & !GPIP_GPADC_RDY_CLR) });
        ((raw & 0xffff) as u16, count)
    }
}

#[inline(always)]
fn cortex_m_like_nop() {
    core::hint::spin_loop();
}

/// Configures a GPIO pad for analog ADC input (AE/ANALOG, func=10).
pub fn configure_analog_pin(pin: u8) {
    const GPIO_CFG_BASE: usize = 0x2000_08C4;
    const SMT: u32 = 1 << 1;
    const DRV_SHIFT: u32 = 2;
    const IE: u32 = 1 << 0;
    const OE: u32 = 1 << 6;
    const AE: u32 = 1 << 7; // analog enable
    const PU: u32 = 1 << 4;
    const PD: u32 = 1 << 5;
    const FUNC_SHIFT: u32 = 8;
    const MODE_SHIFT: u32 = 30;
    const FUNC_ANALOG: u32 = 10;
    let addr = (GPIO_CFG_BASE + pin as usize * 4) as *mut u32;
    // Match SDK analog mode: func=10, AE, no IE/OE/PU/PD.
    let mut v = 0u32;
    v |= AE | SMT;
    v |= FUNC_ANALOG << FUNC_SHIFT;
    v |= 0 << DRV_SHIFT;
    v |= 0 << MODE_SHIFT;
    let _ = (IE, OE, PU, PD);
    unsafe { core::ptr::write_volatile(addr, v) };
}
