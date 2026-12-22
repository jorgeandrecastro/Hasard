//! ADC1 one-shot driver for CH32V203.
//!
//! 12-bit, single regular conversion, software trigger. Pins must be configured
//! as [`crate::gpio::Mode::Analog`] before reading.
//!
//! Blocking by default; with feature `adc-irq` async reads wait on the ADC EOC
//! interrupt (PFIC).

use core::hint::spin_loop;

use crate::pac;
use crate::rcc;
use pac::adc::vals::{Extsel, SampleTime};
use pac::rcc::vals::Adcpre;

/// ADC error.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Error {
    /// The conversion did not complete in time.
    Timeout,
}

/// ADC1 input channel (CH32V203: PA0..PA7 = 0..7, PB0/PB1 = 8/9).
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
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
}

impl Channel {
    pub const fn from_gpio(port: u8, pin: u8) -> Option<Self> {
        match (port, pin) {
            (0, 0) => Some(Self::Ch0),
            (0, 1) => Some(Self::Ch1),
            (0, 2) => Some(Self::Ch2),
            (0, 3) => Some(Self::Ch3),
            (0, 4) => Some(Self::Ch4),
            (0, 5) => Some(Self::Ch5),
            (0, 6) => Some(Self::Ch6),
            (0, 7) => Some(Self::Ch7),
            (1, 0) => Some(Self::Ch8),
            (1, 1) => Some(Self::Ch9),
            _ => None,
        }
    }
}

/// ADC configuration.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub struct Config {
    /// Sample time per channel. Default: 239.5 cycles.
    pub sample_time: SampleTime,
    /// Nominal VDDA in millivolts, used by [`Adc1::read_mv`]. Default: 3300.
    pub vref_mv: u32,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            sample_time: SampleTime::CYCLES239_5,
            vref_mv: 3300,
        }
    }
}

impl Config {
    pub const fn new() -> Self {
        Self {
            sample_time: SampleTime::CYCLES239_5,
            vref_mv: 3300,
        }
    }

    #[must_use]
    pub const fn sample_time(mut self, sample_time: SampleTime) -> Self {
        self.sample_time = sample_time;
        self
    }

    #[must_use]
    pub const fn vref_mv(mut self, vref_mv: u32) -> Self {
        self.vref_mv = vref_mv;
        self
    }
}

/// ADC1 driver (blocking; async one-shot with feature `adc-irq`).
pub struct Adc1 {
    adc: pac::adc::Adc,
    config: Config,
}

impl Adc1 {
    /// Enable ADC1 clock, configure prescaler (/8, safe for 8 MHz HSI), and
    /// perform power-up + calibration.
    pub fn new(config: Config) -> Self {
        rcc::set_adc_prescaler(Adcpre::DIV8);
        rcc::enable_adc1();

        let adc = pac::ADC1;
        // Power on.
        adc.ctlr2().modify(|v| v.set_adon(true));
        spin(2000);
        // Reset calibration, then calibrate.
        adc.ctlr2().modify(|v| v.set_rstcal(true));
        while adc.ctlr2().read().rstcal() {
            spin_loop();
        }
        adc.ctlr2().modify(|v| v.set_cal(true));
        while adc.ctlr2().read().cal() {
            spin_loop();
        }

        // Single conversion, software trigger, right-aligned.
        adc.ctlr2().modify(|v| {
            v.set_cont(false);
            v.set_align(false);
            v.set_extsel(Extsel::SWSTART);
            v.set_exttrig(true);
        });
        adc.rsqr1().modify(|v| v.set_l(0)); // 1 conversion

        #[cfg(feature = "adc-irq")]
        {
            crate::interrupt::enable(34); // ADC global
        }

        Self { adc, config }
    }

    fn start_conversion(&mut self, ch: Channel) {
        let n = ch as u8;
        if n < 10 {
            self.adc.samptr2().modify(|v| v.set_smp(n as usize, self.config.sample_time));
        } else {
            self.adc
                .samptr1()
                .modify(|v| v.set_smp((n - 10) as usize, self.config.sample_time));
        }
        self.adc.rsqr3().modify(|v| v.set_sq(0, n));
        self.adc.statr().modify(|v| v.set_eoc(false));
        self.adc.ctlr2().modify(|v| {
            v.set_swstart(true);
            v.set_adon(true);
        });
    }

    fn finish_conversion(&mut self) -> u16 {
        let data = self.adc.rdatar().read().data();
        self.adc.statr().modify(|v| v.set_eoc(false));
        data
    }

    /// Read a single raw 12-bit sample (0..4095), blocking.
    pub fn read_raw(&mut self, ch: Channel) -> Result<u16, Error> {
        self.start_conversion(ch);
        let mut spins: u32 = 0;
        while !self.adc.statr().read().eoc() {
            spins = spins.wrapping_add(1);
            if spins > 2_000_000 {
                return Err(Error::Timeout);
            }
            spin_loop();
        }
        Ok(self.finish_conversion())
    }

    /// Blocking DMA read of N regular conversions into `buf`.
    ///
    /// Configures ADC1 for continuous scan over a single channel (length = buf.len(),
    /// max 16), enables ADC DMA, and lets DMA1 CH1 copy RDATAR words into `buf`.
    /// Restores single-conversion mode after transfer.
    pub fn read_raw_dma(&mut self, ch: Channel, buf: &mut [u16]) -> Result<(), Error> {
        if buf.is_empty() { return Ok(()); }
        assert!(buf.len() <= 16);
        let adc = self.adc;
        let n = ch as u8;
        // sample time
        if n < 10 { adc.samptr2().modify(|v| v.set_smp(n as usize, self.config.sample_time)); }
        else { adc.samptr1().modify(|v| v.set_smp((n - 10) as usize, self.config.sample_time)); }
        // sequence: fill SQ1..SQn with same channel
        adc.rsqr1().modify(|v| v.set_l((buf.len() - 1) as u8));
        for i in 0..buf.len() {
            if i < 6 {
                adc.rsqr3().modify(|v| v.set_sq(i, n));
            } else if i < 12 {
                adc.rsqr2().modify(|v| v.set_sq(i - 6, n));
            } else {
                adc.rsqr1().modify(|v| v.set_sq(i - 12, n));
            }
        }

        adc.ctlr1().modify(|v| { v.set_scan(true); });
        adc.ctlr2().modify(|v| { v.set_dma(false); v.set_cont(true); });
        adc.statr().modify(|v| v.set_eoc(false));

        // DMA1 CH1: P=ADC1.RDATAR, M=buf, PSize=16 MSize=16, PInc no, MInc yes
        rcc::enable_dma1();
        let c = pac::DMA1.ch(0);
        c.cr().modify(|v| v.set_en(false));
        pac::DMA1.ifcr().write(|v| { v.set_gif(0,true); v.set_tcif(0,true); v.set_htif(0,true); v.set_teif(0,true); });
        c.par().write_value(pac::ADC1.rdatar().as_ptr() as u32);
        c.mar().write_value(buf.as_mut_ptr() as u32);
        c.ndtr().write(|v| v.set_ndt(buf.len() as u16));
        c.cr().write(|v| {
            v.set_mem2mem(false); v.set_pl(ch32_metapac::dma::vals::Pl::HIGH);
            v.set_msize(ch32_metapac::dma::vals::Size::BITS16); v.set_psize(ch32_metapac::dma::vals::Size::BITS16);
            v.set_minc(true); v.set_pinc(false); v.set_circ(false);
            v.set_dir(ch32_metapac::dma::vals::Dir::FROMPERIPHERAL);
            v.set_teie(false); v.set_htie(false); v.set_tcie(false); v.set_en(true);
        });

        adc.ctlr2().modify(|v| { v.set_dma(true); v.set_adon(true); v.set_swstart(true); });

        // poll DMA TC
        let mut spins: u32 = 0;
        loop {
            let isr = pac::DMA1.isr().read();
            if isr.teif(0) { c.cr().modify(|v| v.set_en(false)); pac::DMA1.ifcr().write(|v| v.set_teif(0,true)); adc.ctlr2().modify(|v| { v.set_dma(false); v.set_cont(false); }); adc.ctlr1().modify(|v| { v.set_scan(false); }); adc.rsqr1().modify(|v| v.set_l(0)); return Err(Error::Timeout); }
            if isr.tcif(0) { c.cr().modify(|v| v.set_en(false)); pac::DMA1.ifcr().write(|v| { v.set_gif(0,true); v.set_tcif(0,true); }); break; }
            spins = spins.wrapping_add(1); if spins > 5_000_000 { c.cr().modify(|v| v.set_en(false)); adc.ctlr2().modify(|v| { v.set_dma(false); v.set_cont(false); }); adc.ctlr1().modify(|v| { v.set_scan(false); }); adc.rsqr1().modify(|v| v.set_l(0)); return Err(Error::Timeout); }
            spin_loop();
        }

        // stop continuous, restore
        adc.ctlr2().modify(|v| { v.set_dma(false); v.set_cont(false); v.set_swstart(false); });
        adc.ctlr1().modify(|v| { v.set_scan(false); });
        adc.rsqr1().modify(|v| v.set_l(0));
        adc.statr().modify(|v| v.set_eoc(false));
        Ok(())
    }

    /// Read a single sample and convert to millivolts (assumes linear VDDA), blocking.
    pub fn read_mv(&mut self, ch: Channel) -> Result<u32, Error> {
        let raw = u32::from(self.read_raw(ch)?);
        Ok((raw * self.config.vref_mv) / 4095)
    }

    /// Number of ADC IRQ handler entries observed (meaningful with `adc-irq`).
    pub fn irq_count(&self) -> u32 {
        #[cfg(feature = "adc-irq")]
        {
            return irq::irq_count();
        }
        #[cfg(not(feature = "adc-irq"))]
        {
            0
        }
    }

    /// Read a single raw 12-bit sample, async (waits on EOC IRQ with `adc-irq`).
    #[cfg(feature = "adc-irq")]
    pub async fn read_raw_async(&mut self, ch: Channel) -> Result<u16, Error> {
        self.start_conversion(ch);
        irq::wait_eoc(&self.adc).await?;
        Ok(self.finish_conversion())
    }

    /// Read a single sample in millivolts, async (waits on EOC IRQ with `adc-irq`).
    #[cfg(feature = "adc-irq")]
    pub async fn read_mv_async(&mut self, ch: Channel) -> Result<u32, Error> {
        let raw = u32::from(self.read_raw_async(ch).await?);
        Ok((raw * self.config.vref_mv) / 4095)
    }
}

#[cfg(feature = "adc-irq")]
mod irq {
    use super::*;
    use core::cell::RefCell;
    use core::future::poll_fn;
    use core::sync::atomic::{AtomicU32, Ordering};
    use core::task::{Context, Poll, Waker};
    use critical_section::Mutex;

    static WAKER: Mutex<RefCell<Option<Waker>>> = Mutex::new(RefCell::new(None));
    static IRQ_COUNT: AtomicU32 = AtomicU32::new(0);

    pub(super) fn irq_count() -> u32 {
        IRQ_COUNT.load(Ordering::Relaxed)
    }

    pub(super) async fn wait_eoc(adc: &pac::adc::Adc) -> Result<u16, Error> {
        let mut spins: u32 = 0;
        poll_fn(|cx: &mut Context<'_>| {
            critical_section::with(|cs| {
                if adc.statr().read().eoc() {
                    adc.ctlr1().modify(|v| v.set_eocie(false));
                    return Poll::Ready(Ok(0u16));
                }
                if spins > 2_000_000 {
                    adc.ctlr1().modify(|v| v.set_eocie(false));
                    return Poll::Ready(Err(Error::Timeout));
                }
                spins = spins.wrapping_add(1);
                let mut slot = WAKER.borrow_ref_mut(cs);
                match &*slot {
                    Some(w) if w.will_wake(cx.waker()) => {}
                    _ => *slot = Some(cx.waker().clone()),
                }
                adc.ctlr1().modify(|v| v.set_eocie(true));
                // In case IRQ is missed, keep polling cooperatively.
                cx.waker().wake_by_ref();
                Poll::Pending
            })
        })
        .await
    }

    fn on_interrupt() {
        IRQ_COUNT.fetch_add(1, Ordering::Relaxed);
        let adc = pac::ADC1;
        // Mask to avoid storm; task re-reads EOC and clears it.
        adc.ctlr1().modify(|v| v.set_eocie(false));
        critical_section::with(|cs| {
            if let Some(w) = WAKER.borrow_ref_mut(cs).take() {
                w.wake();
            }
        });
    }

    #[unsafe(no_mangle)]
    extern "C" fn ADC() {
        on_interrupt();
    }
}

fn spin(n: u32) {
    for _ in 0..n {
        spin_loop();
    }
}
