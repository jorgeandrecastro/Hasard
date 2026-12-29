#[doc = "Register `INT_ENA_RTC_W1TC` writer"]
pub type W = crate::W<IntEnaRtcW1tcSpec>;
#[doc = "Field `SLP_WAKEUP_INT_ENA_W1TC` writer - clear sleep wakeup interrupt enable"]
pub type SlpWakeupIntEnaW1tcW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SLP_REJECT_INT_ENA_W1TC` writer - clear sleep reject interrupt enable"]
pub type SlpRejectIntEnaW1tcW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `WDT_INT_ENA_W1TC` writer - clear RTC WDT interrupt enable"]
pub type WdtIntEnaW1tcW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `BROWN_OUT_INT_ENA_W1TC` writer - clear brown out interrupt enable"]
pub type BrownOutIntEnaW1tcW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `MAIN_TIMER_INT_ENA_W1TC` writer - Clear RTC main timer interrupt enable"]
pub type MainTimerIntEnaW1tcW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SWD_INT_ENA_W1TC` writer - clear super watch dog interrupt enable"]
pub type SwdIntEnaW1tcW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `XTAL32K_DEAD_INT_ENA_W1TC` writer - clear xtal32k_dead interrupt enable"]
pub type Xtal32kDeadIntEnaW1tcW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `GLITCH_DET_INT_ENA_W1TC` writer - clear gitch det interrupt enable"]
pub type GlitchDetIntEnaW1tcW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `BBPLL_CAL_INT_ENA_W1TC` writer - clear bbpll cal interrupt enable"]
pub type BbpllCalIntEnaW1tcW<'a, REG> = crate::BitWriter<'a, REG>;
impl W {
    #[doc = "Bit 0 - clear sleep wakeup interrupt enable"]
    #[inline(always)]
    pub fn slp_wakeup_int_ena_w1tc(&mut self) -> SlpWakeupIntEnaW1tcW<'_, IntEnaRtcW1tcSpec> {
        SlpWakeupIntEnaW1tcW::new(self, 0)
    }
    #[doc = "Bit 1 - clear sleep reject interrupt enable"]
    #[inline(always)]
    pub fn slp_reject_int_ena_w1tc(&mut self) -> SlpRejectIntEnaW1tcW<'_, IntEnaRtcW1tcSpec> {
        SlpRejectIntEnaW1tcW::new(self, 1)
    }
    #[doc = "Bit 3 - clear RTC WDT interrupt enable"]
    #[inline(always)]
    pub fn wdt_int_ena_w1tc(&mut self) -> WdtIntEnaW1tcW<'_, IntEnaRtcW1tcSpec> {
        WdtIntEnaW1tcW::new(self, 3)
    }
    #[doc = "Bit 9 - clear brown out interrupt enable"]
    #[inline(always)]
    pub fn brown_out_int_ena_w1tc(&mut self) -> BrownOutIntEnaW1tcW<'_, IntEnaRtcW1tcSpec> {
        BrownOutIntEnaW1tcW::new(self, 9)
    }
    #[doc = "Bit 10 - Clear RTC main timer interrupt enable"]
    #[inline(always)]
    pub fn main_timer_int_ena_w1tc(&mut self) -> MainTimerIntEnaW1tcW<'_, IntEnaRtcW1tcSpec> {
        MainTimerIntEnaW1tcW::new(self, 10)
    }
    #[doc = "Bit 15 - clear super watch dog interrupt enable"]
    #[inline(always)]
    pub fn swd_int_ena_w1tc(&mut self) -> SwdIntEnaW1tcW<'_, IntEnaRtcW1tcSpec> {
        SwdIntEnaW1tcW::new(self, 15)
    }
    #[doc = "Bit 16 - clear xtal32k_dead interrupt enable"]
    #[inline(always)]
    pub fn xtal32k_dead_int_ena_w1tc(&mut self) -> Xtal32kDeadIntEnaW1tcW<'_, IntEnaRtcW1tcSpec> {
        Xtal32kDeadIntEnaW1tcW::new(self, 16)
    }
    #[doc = "Bit 19 - clear gitch det interrupt enable"]
    #[inline(always)]
    pub fn glitch_det_int_ena_w1tc(&mut self) -> GlitchDetIntEnaW1tcW<'_, IntEnaRtcW1tcSpec> {
        GlitchDetIntEnaW1tcW::new(self, 19)
    }
    #[doc = "Bit 20 - clear bbpll cal interrupt enable"]
    #[inline(always)]
    pub fn bbpll_cal_int_ena_w1tc(&mut self) -> BbpllCalIntEnaW1tcW<'_, IntEnaRtcW1tcSpec> {
        BbpllCalIntEnaW1tcW::new(self, 20)
    }
}
#[doc = "rtc configure register\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`int_ena_rtc_w1tc::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IntEnaRtcW1tcSpec;
impl crate::RegisterSpec for IntEnaRtcW1tcSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`int_ena_rtc_w1tc::W`](W) writer structure"]
impl crate::Writable for IntEnaRtcW1tcSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets INT_ENA_RTC_W1TC to value 0"]
impl crate::Resettable for IntEnaRtcW1tcSpec {}
