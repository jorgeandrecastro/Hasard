//! Blocking ADC driver for the GD32VW553 `ADC` (single instance).
//!
//! Single conversions by software trigger with EOC polling, following
//! the SPL (`adc_clock_config`, `adc_enable`,
//! `adc_routine_channel_config`, `adc_software_trigger_enable`).
//! Channels 0-8 are external inputs; channel 9 is the temperature
//! sensor and channel 10 is Vrefint (both need the temperature-sensor
//! path enabled, done in [`Adc::new`]). There is no calibration
//! sequence on this chip's ADC (none exists in the SPL).
//!
//! `new` also enables the ADC clock in RCU (APB2). Pin routing for
//! external channels is the caller's job (analog mode). Not yet
//! validated on hardware.

use crate::pac;

/// ADC input channel.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Channel {
    /// External input 0.
    Ch0 = 0,
    /// External input 1.
    Ch1 = 1,
    /// External input 2.
    Ch2 = 2,
    /// External input 3.
    Ch3 = 3,
    /// External input 4.
    Ch4 = 4,
    /// External input 5.
    Ch5 = 5,
    /// External input 6.
    Ch6 = 6,
    /// External input 7.
    Ch7 = 7,
    /// External input 8.
    Ch8 = 8,
    /// Internal temperature sensor.
    Temperature = 9,
    /// Internal Vrefint reference.
    Vref = 10,
}

impl Channel {
    fn code(self) -> u32 {
        self as u32
    }
}

/// Sampling time (in ADC clock cycles, `.5` steps per the SPL table).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SampleTime {
    /// 1.5 cycles.
    Cycles1_5 = 0,
    /// 2.5 cycles.
    Cycles2_5 = 1,
    /// 14.5 cycles.
    Cycles14_5 = 2,
    /// 27.5 cycles.
    Cycles27_5 = 3,
    /// 55.5 cycles (SPL temperature example value).
    Cycles55_5 = 4,
    /// 83.5 cycles.
    Cycles83_5 = 5,
    /// 111.5 cycles.
    Cycles111_5 = 6,
    /// 143.5 cycles.
    Cycles143_5 = 7,
}

impl SampleTime {
    fn code(self) -> u32 {
        self as u32
    }
}

/// ADC clock prescaler (`ADC_CCTL.ADCCK`, SPL `adc_clock_config`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ClockPrescaler {
    /// PCLK2 / 2.
    Pclk2Div2 = 0,
    /// PCLK2 / 4.
    Pclk2Div4 = 1,
    /// PCLK2 / 6 (SPL temperature example value).
    Pclk2Div6 = 2,
    /// PCLK2 / 8.
    Pclk2Div8 = 3,
    /// HCLK / 5.
    HclkDiv5 = 4,
    /// HCLK / 6.
    HclkDiv6 = 5,
    /// HCLK / 10.
    HclkDiv10 = 6,
    /// HCLK / 20.
    HclkDiv20 = 7,
}

impl ClockPrescaler {
    fn code(self) -> u32 {
        self as u32
    }
}

/// ADC configuration.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Config {
    /// ADC clock prescaler.
    pub prescaler: ClockPrescaler,
    /// Sample time applied to every channel read.
    pub sample_time: SampleTime,
}

impl Default for Config {
    /// SPL temperature-example values: PCLK2/6, 55.5 cycles.
    fn default() -> Self {
        Self {
            prescaler: ClockPrescaler::Pclk2Div6,
            sample_time: SampleTime::Cycles55_5,
        }
    }
}

/// Blocking ADC driver (12-bit, single conversion per read).
pub struct Adc {
    regs: pac::Adc,
    config: Config,
}

impl Adc {
    /// Creates the ADC: enables its RCU clock, sets the clock
    /// prescaler, enables the temperature-sensor/Vrefint path,
    /// configures a 1-conversion routine sequence and enables the
    /// ADC (with the SPL example's post-enable settling spin).
    pub fn new(regs: pac::Adc, config: Config) -> Self {
        // ADC clock enable (APB2). SAFETY: fixed-layout RCU block.
        let rcu = unsafe { &*(pac::memory_map::RCU_BASE as *const pac::rcu::RegisterBlock) };
        rcu.apb2en().modify(|_r, w| w.adcen().set_bit());

        let adc = Self { regs, config };
        adc.regs.cctl().modify(|_r, w| unsafe {
            w.adcck().bits(config.prescaler.code() as u8);
            w.tsvren().set_bit()
        });
        // Routine sequence length = 1 (RSQ0.RL = 0); rank slots unused.
        adc.regs.rsq0().write(|w| unsafe { w.bits(0) });
        adc.regs.rsq1().write(|w| unsafe { w.bits(0) });
        adc.regs.ctl1().modify(|_r, w| {
            w.dma().clear_bit();
            w.ctn().clear_bit();
            w.adcon().set_bit()
        });
        // Stabilization spin (~1 ms at 16 MHz), as in the SPL examples.
        for _ in 0..32_000 {
            core::hint::spin_loop();
        }
        adc
    }

    fn set_sample_time(&self, channel: Channel) {
        let code = channel.code();
        let shift = if code < 8 { 3 * code } else { 3 * (code - 8) };
        let mask: u32 = 0b111 << shift;
        let value = self.config.sample_time.code() << shift;
        if code < 8 {
            let reg = self.regs.sampt1();
            let mut v = reg.read().bits();
            v = (v & !mask) | value;
            reg.write(|w| unsafe { w.bits(v) });
        } else {
            let reg = self.regs.sampt0();
            let mut v = reg.read().bits();
            v = (v & !mask) | value;
            reg.write(|w| unsafe { w.bits(v) });
        }
    }

    /// Performs one single-shot conversion of `channel` and returns
    /// the 12-bit result (0..=4095).
    pub fn read(&mut self, channel: Channel) -> u16 {
        self.set_sample_time(channel);
        // Rank 0 of the routine sequence lives in RSQ2[4:0].
        self.regs.rsq2().write(|w| unsafe { w.bits(channel.code()) });
        self.regs.ctl1().modify(|_r, w| w.swrcst().set_bit());
        while self.regs.stat().read().eoc().bit_is_clear() {}
        self.regs.rdata().read().rdata().bits()
    }
}
