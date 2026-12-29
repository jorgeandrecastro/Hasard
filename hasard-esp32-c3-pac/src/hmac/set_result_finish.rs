#[doc = "Register `SET_RESULT_FINISH` writer"]
pub type W = crate::W<SetResultFinishSpec>;
#[doc = "Field `SET_RESULT_END` writer - After read result from upstream, then let hmac back to idle."]
pub type SetResultEndW<'a, REG> = crate::BitWriter<'a, REG>;
impl W {
    #[doc = "Bit 0 - After read result from upstream, then let hmac back to idle."]
    #[inline(always)]
    pub fn set_result_end(&mut self) -> SetResultEndW<'_, SetResultFinishSpec> {
        SetResultEndW::new(self, 0)
    }
}
#[doc = "Process control register 4.\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`set_result_finish::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SetResultFinishSpec;
impl crate::RegisterSpec for SetResultFinishSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`set_result_finish::W`](W) writer structure"]
impl crate::Writable for SetResultFinishSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets SET_RESULT_FINISH to value 0"]
impl crate::Resettable for SetResultFinishSpec {}
