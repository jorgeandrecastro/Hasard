#[doc = "Register `ULP_CP_TIMER_1` reader"]
pub type R = crate::R<UlpCpTimer1Spec>;
#[doc = "Register `ULP_CP_TIMER_1` writer"]
pub type W = crate::W<UlpCpTimer1Spec>;
#[doc = "Field `ULP_CP_TIMER_SLP_CYCLE` reader - sleep cycles for ULP-coprocessor timer"]
pub type UlpCpTimerSlpCycleR = crate::FieldReader<u32>;
#[doc = "Field `ULP_CP_TIMER_SLP_CYCLE` writer - sleep cycles for ULP-coprocessor timer"]
pub type UlpCpTimerSlpCycleW<'a, REG> = crate::FieldWriter<'a, REG, 24, u32>;
impl R {
    #[doc = "Bits 8:31 - sleep cycles for ULP-coprocessor timer"]
    #[inline(always)]
    pub fn ulp_cp_timer_slp_cycle(&self) -> UlpCpTimerSlpCycleR {
        UlpCpTimerSlpCycleR::new((self.bits >> 8) & 0x00ff_ffff)
    }
}
impl W {
    #[doc = "Bits 8:31 - sleep cycles for ULP-coprocessor timer"]
    #[inline(always)]
    pub fn ulp_cp_timer_slp_cycle(&mut self) -> UlpCpTimerSlpCycleW<'_, UlpCpTimer1Spec> {
        UlpCpTimerSlpCycleW::new(self, 8)
    }
}
#[doc = "rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`ulp_cp_timer_1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ulp_cp_timer_1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct UlpCpTimer1Spec;
impl crate::RegisterSpec for UlpCpTimer1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ulp_cp_timer_1::R`](R) reader structure"]
impl crate::Readable for UlpCpTimer1Spec {}
#[doc = "`write(|w| ..)` method takes [`ulp_cp_timer_1::W`](W) writer structure"]
impl crate::Writable for UlpCpTimer1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ULP_CP_TIMER_1 to value 0xc800"]
impl crate::Resettable for UlpCpTimer1Spec {
    const RESET_VALUE: u32 = 0xc800;
}
