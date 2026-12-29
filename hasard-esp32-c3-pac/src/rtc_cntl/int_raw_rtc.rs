#[doc = "Register `INT_RAW_RTC` reader"]
pub type R = crate::R<IntRawRtcSpec>;
#[doc = "Field `SLP_WAKEUP_INT_RAW` reader - sleep wakeup interrupt raw"]
pub type SlpWakeupIntRawR = crate::BitReader;
#[doc = "Field `SLP_REJECT_INT_RAW` reader - sleep reject interrupt raw"]
pub type SlpRejectIntRawR = crate::BitReader;
#[doc = "Field `WDT_INT_RAW` reader - RTC WDT interrupt raw"]
pub type WdtIntRawR = crate::BitReader;
#[doc = "Field `BROWN_OUT_INT_RAW` reader - brown out interrupt raw"]
pub type BrownOutIntRawR = crate::BitReader;
#[doc = "Field `MAIN_TIMER_INT_RAW` reader - RTC main timer interrupt raw"]
pub type MainTimerIntRawR = crate::BitReader;
#[doc = "Field `SWD_INT_RAW` reader - super watch dog interrupt raw"]
pub type SwdIntRawR = crate::BitReader;
#[doc = "Field `XTAL32K_DEAD_INT_RAW` reader - xtal32k dead detection interrupt raw"]
pub type Xtal32kDeadIntRawR = crate::BitReader;
#[doc = "Field `GLITCH_DET_INT_RAW` reader - glitch_det_interrupt_raw"]
pub type GlitchDetIntRawR = crate::BitReader;
#[doc = "Field `BBPLL_CAL_INT_RAW` reader - bbpll cal end interrupt state"]
pub type BbpllCalIntRawR = crate::BitReader;
impl R {
    #[doc = "Bit 0 - sleep wakeup interrupt raw"]
    #[inline(always)]
    pub fn slp_wakeup_int_raw(&self) -> SlpWakeupIntRawR {
        SlpWakeupIntRawR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - sleep reject interrupt raw"]
    #[inline(always)]
    pub fn slp_reject_int_raw(&self) -> SlpRejectIntRawR {
        SlpRejectIntRawR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 3 - RTC WDT interrupt raw"]
    #[inline(always)]
    pub fn wdt_int_raw(&self) -> WdtIntRawR {
        WdtIntRawR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 9 - brown out interrupt raw"]
    #[inline(always)]
    pub fn brown_out_int_raw(&self) -> BrownOutIntRawR {
        BrownOutIntRawR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - RTC main timer interrupt raw"]
    #[inline(always)]
    pub fn main_timer_int_raw(&self) -> MainTimerIntRawR {
        MainTimerIntRawR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 15 - super watch dog interrupt raw"]
    #[inline(always)]
    pub fn swd_int_raw(&self) -> SwdIntRawR {
        SwdIntRawR::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - xtal32k dead detection interrupt raw"]
    #[inline(always)]
    pub fn xtal32k_dead_int_raw(&self) -> Xtal32kDeadIntRawR {
        Xtal32kDeadIntRawR::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 19 - glitch_det_interrupt_raw"]
    #[inline(always)]
    pub fn glitch_det_int_raw(&self) -> GlitchDetIntRawR {
        GlitchDetIntRawR::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - bbpll cal end interrupt state"]
    #[inline(always)]
    pub fn bbpll_cal_int_raw(&self) -> BbpllCalIntRawR {
        BbpllCalIntRawR::new(((self.bits >> 20) & 1) != 0)
    }
}
#[doc = "rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`int_raw_rtc::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IntRawRtcSpec;
impl crate::RegisterSpec for IntRawRtcSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`int_raw_rtc::R`](R) reader structure"]
impl crate::Readable for IntRawRtcSpec {}
#[doc = "`reset()` method sets INT_RAW_RTC to value 0"]
impl crate::Resettable for IntRawRtcSpec {}
