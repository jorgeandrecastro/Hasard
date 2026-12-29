#[doc = "Register `INT_CLR_RTC` writer"]
pub type W = crate::W<IntClrRtcSpec>;
#[doc = "Field `SLP_WAKEUP_INT_CLR` writer - Clear sleep wakeup interrupt state"]
pub type SlpWakeupIntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SLP_REJECT_INT_CLR` writer - Clear sleep reject interrupt state"]
pub type SlpRejectIntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `WDT_INT_CLR` writer - Clear RTC WDT interrupt state"]
pub type WdtIntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `BROWN_OUT_INT_CLR` writer - Clear brown out interrupt state"]
pub type BrownOutIntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `MAIN_TIMER_INT_CLR` writer - Clear RTC main timer interrupt state"]
pub type MainTimerIntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SWD_INT_CLR` writer - Clear super watch dog interrupt state"]
pub type SwdIntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `XTAL32K_DEAD_INT_CLR` writer - Clear RTC WDT interrupt state"]
pub type Xtal32kDeadIntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `GLITCH_DET_INT_CLR` writer - Clear glitch det interrupt state"]
pub type GlitchDetIntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `BBPLL_CAL_INT_CLR` writer - clear bbpll cal end interrupt state"]
pub type BbpllCalIntClrW<'a, REG> = crate::BitWriter<'a, REG>;
impl W {
    #[doc = "Bit 0 - Clear sleep wakeup interrupt state"]
    #[inline(always)]
    pub fn slp_wakeup_int_clr(&mut self) -> SlpWakeupIntClrW<'_, IntClrRtcSpec> {
        SlpWakeupIntClrW::new(self, 0)
    }
    #[doc = "Bit 1 - Clear sleep reject interrupt state"]
    #[inline(always)]
    pub fn slp_reject_int_clr(&mut self) -> SlpRejectIntClrW<'_, IntClrRtcSpec> {
        SlpRejectIntClrW::new(self, 1)
    }
    #[doc = "Bit 3 - Clear RTC WDT interrupt state"]
    #[inline(always)]
    pub fn wdt_int_clr(&mut self) -> WdtIntClrW<'_, IntClrRtcSpec> {
        WdtIntClrW::new(self, 3)
    }
    #[doc = "Bit 9 - Clear brown out interrupt state"]
    #[inline(always)]
    pub fn brown_out_int_clr(&mut self) -> BrownOutIntClrW<'_, IntClrRtcSpec> {
        BrownOutIntClrW::new(self, 9)
    }
    #[doc = "Bit 10 - Clear RTC main timer interrupt state"]
    #[inline(always)]
    pub fn main_timer_int_clr(&mut self) -> MainTimerIntClrW<'_, IntClrRtcSpec> {
        MainTimerIntClrW::new(self, 10)
    }
    #[doc = "Bit 15 - Clear super watch dog interrupt state"]
    #[inline(always)]
    pub fn swd_int_clr(&mut self) -> SwdIntClrW<'_, IntClrRtcSpec> {
        SwdIntClrW::new(self, 15)
    }
    #[doc = "Bit 16 - Clear RTC WDT interrupt state"]
    #[inline(always)]
    pub fn xtal32k_dead_int_clr(&mut self) -> Xtal32kDeadIntClrW<'_, IntClrRtcSpec> {
        Xtal32kDeadIntClrW::new(self, 16)
    }
    #[doc = "Bit 19 - Clear glitch det interrupt state"]
    #[inline(always)]
    pub fn glitch_det_int_clr(&mut self) -> GlitchDetIntClrW<'_, IntClrRtcSpec> {
        GlitchDetIntClrW::new(self, 19)
    }
    #[doc = "Bit 20 - clear bbpll cal end interrupt state"]
    #[inline(always)]
    pub fn bbpll_cal_int_clr(&mut self) -> BbpllCalIntClrW<'_, IntClrRtcSpec> {
        BbpllCalIntClrW::new(self, 20)
    }
}
#[doc = "rtc configure register\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`int_clr_rtc::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IntClrRtcSpec;
impl crate::RegisterSpec for IntClrRtcSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`int_clr_rtc::W`](W) writer structure"]
impl crate::Writable for IntClrRtcSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets INT_CLR_RTC to value 0"]
impl crate::Resettable for IntClrRtcSpec {}
