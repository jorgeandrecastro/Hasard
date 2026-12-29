#[doc = "Register `INT_ENA_RTC` reader"]
pub type R = crate::R<IntEnaRtcSpec>;
#[doc = "Register `INT_ENA_RTC` writer"]
pub type W = crate::W<IntEnaRtcSpec>;
#[doc = "Field `SLP_WAKEUP_INT_ENA` reader - enable sleep wakeup interrupt"]
pub type SlpWakeupIntEnaR = crate::BitReader;
#[doc = "Field `SLP_WAKEUP_INT_ENA` writer - enable sleep wakeup interrupt"]
pub type SlpWakeupIntEnaW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SLP_REJECT_INT_ENA` reader - enable sleep reject interrupt"]
pub type SlpRejectIntEnaR = crate::BitReader;
#[doc = "Field `SLP_REJECT_INT_ENA` writer - enable sleep reject interrupt"]
pub type SlpRejectIntEnaW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `WDT_INT_ENA` reader - enable RTC WDT interrupt"]
pub type WdtIntEnaR = crate::BitReader;
#[doc = "Field `WDT_INT_ENA` writer - enable RTC WDT interrupt"]
pub type WdtIntEnaW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `BROWN_OUT_INT_ENA` reader - enable brown out interrupt"]
pub type BrownOutIntEnaR = crate::BitReader;
#[doc = "Field `BROWN_OUT_INT_ENA` writer - enable brown out interrupt"]
pub type BrownOutIntEnaW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `MAIN_TIMER_INT_ENA` reader - enable RTC main timer interrupt"]
pub type MainTimerIntEnaR = crate::BitReader;
#[doc = "Field `MAIN_TIMER_INT_ENA` writer - enable RTC main timer interrupt"]
pub type MainTimerIntEnaW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SWD_INT_ENA` reader - enable super watch dog interrupt"]
pub type SwdIntEnaR = crate::BitReader;
#[doc = "Field `SWD_INT_ENA` writer - enable super watch dog interrupt"]
pub type SwdIntEnaW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `XTAL32K_DEAD_INT_ENA` reader - enable xtal32k_dead interrupt"]
pub type Xtal32kDeadIntEnaR = crate::BitReader;
#[doc = "Field `XTAL32K_DEAD_INT_ENA` writer - enable xtal32k_dead interrupt"]
pub type Xtal32kDeadIntEnaW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `GLITCH_DET_INT_ENA` reader - enbale gitch det interrupt"]
pub type GlitchDetIntEnaR = crate::BitReader;
#[doc = "Field `GLITCH_DET_INT_ENA` writer - enbale gitch det interrupt"]
pub type GlitchDetIntEnaW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `BBPLL_CAL_INT_ENA` reader - enbale bbpll cal end interrupt"]
pub type BbpllCalIntEnaR = crate::BitReader;
#[doc = "Field `BBPLL_CAL_INT_ENA` writer - enbale bbpll cal end interrupt"]
pub type BbpllCalIntEnaW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - enable sleep wakeup interrupt"]
    #[inline(always)]
    pub fn slp_wakeup_int_ena(&self) -> SlpWakeupIntEnaR {
        SlpWakeupIntEnaR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - enable sleep reject interrupt"]
    #[inline(always)]
    pub fn slp_reject_int_ena(&self) -> SlpRejectIntEnaR {
        SlpRejectIntEnaR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 3 - enable RTC WDT interrupt"]
    #[inline(always)]
    pub fn wdt_int_ena(&self) -> WdtIntEnaR {
        WdtIntEnaR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 9 - enable brown out interrupt"]
    #[inline(always)]
    pub fn brown_out_int_ena(&self) -> BrownOutIntEnaR {
        BrownOutIntEnaR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - enable RTC main timer interrupt"]
    #[inline(always)]
    pub fn main_timer_int_ena(&self) -> MainTimerIntEnaR {
        MainTimerIntEnaR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 15 - enable super watch dog interrupt"]
    #[inline(always)]
    pub fn swd_int_ena(&self) -> SwdIntEnaR {
        SwdIntEnaR::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - enable xtal32k_dead interrupt"]
    #[inline(always)]
    pub fn xtal32k_dead_int_ena(&self) -> Xtal32kDeadIntEnaR {
        Xtal32kDeadIntEnaR::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 19 - enbale gitch det interrupt"]
    #[inline(always)]
    pub fn glitch_det_int_ena(&self) -> GlitchDetIntEnaR {
        GlitchDetIntEnaR::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - enbale bbpll cal end interrupt"]
    #[inline(always)]
    pub fn bbpll_cal_int_ena(&self) -> BbpllCalIntEnaR {
        BbpllCalIntEnaR::new(((self.bits >> 20) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - enable sleep wakeup interrupt"]
    #[inline(always)]
    pub fn slp_wakeup_int_ena(&mut self) -> SlpWakeupIntEnaW<'_, IntEnaRtcSpec> {
        SlpWakeupIntEnaW::new(self, 0)
    }
    #[doc = "Bit 1 - enable sleep reject interrupt"]
    #[inline(always)]
    pub fn slp_reject_int_ena(&mut self) -> SlpRejectIntEnaW<'_, IntEnaRtcSpec> {
        SlpRejectIntEnaW::new(self, 1)
    }
    #[doc = "Bit 3 - enable RTC WDT interrupt"]
    #[inline(always)]
    pub fn wdt_int_ena(&mut self) -> WdtIntEnaW<'_, IntEnaRtcSpec> {
        WdtIntEnaW::new(self, 3)
    }
    #[doc = "Bit 9 - enable brown out interrupt"]
    #[inline(always)]
    pub fn brown_out_int_ena(&mut self) -> BrownOutIntEnaW<'_, IntEnaRtcSpec> {
        BrownOutIntEnaW::new(self, 9)
    }
    #[doc = "Bit 10 - enable RTC main timer interrupt"]
    #[inline(always)]
    pub fn main_timer_int_ena(&mut self) -> MainTimerIntEnaW<'_, IntEnaRtcSpec> {
        MainTimerIntEnaW::new(self, 10)
    }
    #[doc = "Bit 15 - enable super watch dog interrupt"]
    #[inline(always)]
    pub fn swd_int_ena(&mut self) -> SwdIntEnaW<'_, IntEnaRtcSpec> {
        SwdIntEnaW::new(self, 15)
    }
    #[doc = "Bit 16 - enable xtal32k_dead interrupt"]
    #[inline(always)]
    pub fn xtal32k_dead_int_ena(&mut self) -> Xtal32kDeadIntEnaW<'_, IntEnaRtcSpec> {
        Xtal32kDeadIntEnaW::new(self, 16)
    }
    #[doc = "Bit 19 - enbale gitch det interrupt"]
    #[inline(always)]
    pub fn glitch_det_int_ena(&mut self) -> GlitchDetIntEnaW<'_, IntEnaRtcSpec> {
        GlitchDetIntEnaW::new(self, 19)
    }
    #[doc = "Bit 20 - enbale bbpll cal end interrupt"]
    #[inline(always)]
    pub fn bbpll_cal_int_ena(&mut self) -> BbpllCalIntEnaW<'_, IntEnaRtcSpec> {
        BbpllCalIntEnaW::new(self, 20)
    }
}
#[doc = "rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`int_ena_rtc::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`int_ena_rtc::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IntEnaRtcSpec;
impl crate::RegisterSpec for IntEnaRtcSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`int_ena_rtc::R`](R) reader structure"]
impl crate::Readable for IntEnaRtcSpec {}
#[doc = "`write(|w| ..)` method takes [`int_ena_rtc::W`](W) writer structure"]
impl crate::Writable for IntEnaRtcSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets INT_ENA_RTC to value 0"]
impl crate::Resettable for IntEnaRtcSpec {}
