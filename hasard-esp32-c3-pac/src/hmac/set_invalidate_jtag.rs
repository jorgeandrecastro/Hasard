#[doc = "Register `SET_INVALIDATE_JTAG` writer"]
pub type W = crate::W<SetInvalidateJtagSpec>;
#[doc = "Field `SET_INVALIDATE_JTAG` writer - Clear result from hmac downstream JTAG."]
pub type SetInvalidateJtagW<'a, REG> = crate::BitWriter<'a, REG>;
impl W {
    #[doc = "Bit 0 - Clear result from hmac downstream JTAG."]
    #[inline(always)]
    pub fn set_invalidate_jtag(&mut self) -> SetInvalidateJtagW<'_, SetInvalidateJtagSpec> {
        SetInvalidateJtagW::new(self, 0)
    }
}
#[doc = "Invalidate register 0.\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`set_invalidate_jtag::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SetInvalidateJtagSpec;
impl crate::RegisterSpec for SetInvalidateJtagSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`set_invalidate_jtag::W`](W) writer structure"]
impl crate::Writable for SetInvalidateJtagSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets SET_INVALIDATE_JTAG to value 0"]
impl crate::Resettable for SetInvalidateJtagSpec {}
