#[doc = "Register `CONTINUE` writer"]
pub type W = crate::W<ContinueSpec>;
#[doc = "Field `CONTINUE` writer - Reserved."]
pub type ContinueW<'a, REG> = crate::FieldWriter<'a, REG, 31, u32>;
impl W {
    #[doc = "Bits 1:31 - Reserved."]
    #[inline(always)]
    pub fn continue_(&mut self) -> ContinueW<'_, ContinueSpec> {
        ContinueW::new(self, 1)
    }
}
#[doc = "Typical SHA configuration register 1.\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`continue_::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ContinueSpec;
impl crate::RegisterSpec for ContinueSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`continue_::W`](W) writer structure"]
impl crate::Writable for ContinueSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CONTINUE to value 0"]
impl crate::Resettable for ContinueSpec {}
