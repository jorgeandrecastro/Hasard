#[doc = "Register `INT_ENA_RTC_W1TS` writer"]
pub type W = crate::W<IntEnaRtcW1tsSpec>;
#[doc = "Field `SLP_WAKEUP_INT_ENA_W1TS` writer - enable sleep wakeup interrupt"]
pub type SlpWakeupIntEnaW1tsW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SLP_REJECT_INT_ENA_W1TS` writer - enable sleep reject interrupt"]
pub type SlpRejectIntEnaW1tsW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `WDT_INT_ENA_W1TS` writer - enable RTC WDT interrupt"]
pub type WdtIntEnaW1tsW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `BROWN_OUT_INT_ENA_W1TS` writer - enable brown out interrupt"]
pub type BrownOutIntEnaW1tsW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `MAIN_TIMER_INT_ENA_W1TS` writer - enable RTC main timer interrupt"]
pub type MainTimerIntEnaW1tsW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SWD_INT_ENA_W1TS` writer - enable super watch dog interrupt"]
pub type SwdIntEnaW1tsW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `XTAL32K_DEAD_INT_ENA_W1TS` writer - enable xtal32k_dead interrupt"]
pub type Xtal32kDeadIntEnaW1tsW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `GLITCH_DET_INT_ENA_W1TS` writer - enbale gitch det interrupt"]
pub type GlitchDetIntEnaW1tsW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `BBPLL_CAL_INT_ENA_W1TS` writer - enbale bbpll cal interrupt"]
pub type BbpllCalIntEnaW1tsW<'a, REG> = crate::BitWriter<'a, REG>;
impl W {
    #[doc = "Bit 0 - enable sleep wakeup interrupt"]
    #[inline(always)]
    pub fn slp_wakeup_int_ena_w1ts(&mut self) -> SlpWakeupIntEnaW1tsW<'_, IntEnaRtcW1tsSpec> {
        SlpWakeupIntEnaW1tsW::new(self, 0)
    }
    #[doc = "Bit 1 - enable sleep reject interrupt"]
    #[inline(always)]
    pub fn slp_reject_int_ena_w1ts(&mut self) -> SlpRejectIntEnaW1tsW<'_, IntEnaRtcW1tsSpec> {
        SlpRejectIntEnaW1tsW::new(self, 1)
    }
    #[doc = "Bit 3 - enable RTC WDT interrupt"]
    #[inline(always)]
    pub fn wdt_int_ena_w1ts(&mut self) -> WdtIntEnaW1tsW<'_, IntEnaRtcW1tsSpec> {
        WdtIntEnaW1tsW::new(self, 3)
    }
    #[doc = "Bit 9 - enable brown out interrupt"]
    #[inline(always)]
    pub fn brown_out_int_ena_w1ts(&mut self) -> BrownOutIntEnaW1tsW<'_, IntEnaRtcW1tsSpec> {
        BrownOutIntEnaW1tsW::new(self, 9)
    }
    #[doc = "Bit 10 - enable RTC main timer interrupt"]
    #[inline(always)]
    pub fn main_timer_int_ena_w1ts(&mut self) -> MainTimerIntEnaW1tsW<'_, IntEnaRtcW1tsSpec> {
        MainTimerIntEnaW1tsW::new(self, 10)
    }
    #[doc = "Bit 15 - enable super watch dog interrupt"]
    #[inline(always)]
    pub fn swd_int_ena_w1ts(&mut self) -> SwdIntEnaW1tsW<'_, IntEnaRtcW1tsSpec> {
        SwdIntEnaW1tsW::new(self, 15)
    }
    #[doc = "Bit 16 - enable xtal32k_dead interrupt"]
    #[inline(always)]
    pub fn xtal32k_dead_int_ena_w1ts(&mut self) -> Xtal32kDeadIntEnaW1tsW<'_, IntEnaRtcW1tsSpec> {
        Xtal32kDeadIntEnaW1tsW::new(self, 16)
    }
    #[doc = "Bit 19 - enbale gitch det interrupt"]
    #[inline(always)]
    pub fn glitch_det_int_ena_w1ts(&mut self) -> GlitchDetIntEnaW1tsW<'_, IntEnaRtcW1tsSpec> {
        GlitchDetIntEnaW1tsW::new(self, 19)
    }
    #[doc = "Bit 20 - enbale bbpll cal interrupt"]
    #[inline(always)]
    pub fn bbpll_cal_int_ena_w1ts(&mut self) -> BbpllCalIntEnaW1tsW<'_, IntEnaRtcW1tsSpec> {
        BbpllCalIntEnaW1tsW::new(self, 20)
    }
}
#[doc = "rtc configure register\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`int_ena_rtc_w1ts::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IntEnaRtcW1tsSpec;
impl crate::RegisterSpec for IntEnaRtcW1tsSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`int_ena_rtc_w1ts::W`](W) writer structure"]
impl crate::Writable for IntEnaRtcW1tsSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets INT_ENA_RTC_W1TS to value 0"]
impl crate::Resettable for IntEnaRtcW1tsSpec {}
