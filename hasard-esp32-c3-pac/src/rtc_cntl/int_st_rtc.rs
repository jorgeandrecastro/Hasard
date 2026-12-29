#[doc = "Register `INT_ST_RTC` reader"]
pub type R = crate::R<IntStRtcSpec>;
#[doc = "Field `SLP_WAKEUP_INT_ST` reader - sleep wakeup interrupt state"]
pub type SlpWakeupIntStR = crate::BitReader;
#[doc = "Field `SLP_REJECT_INT_ST` reader - sleep reject interrupt state"]
pub type SlpRejectIntStR = crate::BitReader;
#[doc = "Field `WDT_INT_ST` reader - RTC WDT interrupt state"]
pub type WdtIntStR = crate::BitReader;
#[doc = "Field `BROWN_OUT_INT_ST` reader - brown out interrupt state"]
pub type BrownOutIntStR = crate::BitReader;
#[doc = "Field `MAIN_TIMER_INT_ST` reader - RTC main timer interrupt state"]
pub type MainTimerIntStR = crate::BitReader;
#[doc = "Field `SWD_INT_ST` reader - super watch dog interrupt state"]
pub type SwdIntStR = crate::BitReader;
#[doc = "Field `XTAL32K_DEAD_INT_ST` reader - xtal32k dead detection interrupt state"]
pub type Xtal32kDeadIntStR = crate::BitReader;
#[doc = "Field `GLITCH_DET_INT_ST` reader - glitch_det_interrupt state"]
pub type GlitchDetIntStR = crate::BitReader;
#[doc = "Field `BBPLL_CAL_INT_ST` reader - bbpll cal end interrupt state"]
pub type BbpllCalIntStR = crate::BitReader;
impl R {
    #[doc = "Bit 0 - sleep wakeup interrupt state"]
    #[inline(always)]
    pub fn slp_wakeup_int_st(&self) -> SlpWakeupIntStR {
        SlpWakeupIntStR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - sleep reject interrupt state"]
    #[inline(always)]
    pub fn slp_reject_int_st(&self) -> SlpRejectIntStR {
        SlpRejectIntStR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 3 - RTC WDT interrupt state"]
    #[inline(always)]
    pub fn wdt_int_st(&self) -> WdtIntStR {
        WdtIntStR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 9 - brown out interrupt state"]
    #[inline(always)]
    pub fn brown_out_int_st(&self) -> BrownOutIntStR {
        BrownOutIntStR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - RTC main timer interrupt state"]
    #[inline(always)]
    pub fn main_timer_int_st(&self) -> MainTimerIntStR {
        MainTimerIntStR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 15 - super watch dog interrupt state"]
    #[inline(always)]
    pub fn swd_int_st(&self) -> SwdIntStR {
        SwdIntStR::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - xtal32k dead detection interrupt state"]
    #[inline(always)]
    pub fn xtal32k_dead_int_st(&self) -> Xtal32kDeadIntStR {
        Xtal32kDeadIntStR::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 19 - glitch_det_interrupt state"]
    #[inline(always)]
    pub fn glitch_det_int_st(&self) -> GlitchDetIntStR {
        GlitchDetIntStR::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - bbpll cal end interrupt state"]
    #[inline(always)]
    pub fn bbpll_cal_int_st(&self) -> BbpllCalIntStR {
        BbpllCalIntStR::new(((self.bits >> 20) & 1) != 0)
    }
}
#[doc = "rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`int_st_rtc::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IntStRtcSpec;
impl crate::RegisterSpec for IntStRtcSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`int_st_rtc::R`](R) reader structure"]
impl crate::Readable for IntStRtcSpec {}
#[doc = "`reset()` method sets INT_ST_RTC to value 0"]
impl crate::Resettable for IntStRtcSpec {}
