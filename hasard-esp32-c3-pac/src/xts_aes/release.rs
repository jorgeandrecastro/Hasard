#[doc = "Register `RELEASE` writer"]
pub type W = crate::W<ReleaseSpec>;
#[doc = "Field `RELEASE` writer - Set this bit to release the manual encrypted result, after that the result will be visible to spi"]
pub type ReleaseW<'a, REG> = crate::BitWriter<'a, REG>;
impl W {
    #[doc = "Bit 0 - Set this bit to release the manual encrypted result, after that the result will be visible to spi"]
    #[inline(always)]
    pub fn release(&mut self) -> ReleaseW<'_, ReleaseSpec> {
        ReleaseW::new(self, 0)
    }
}
#[doc = "XTS-AES release register\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`release::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ReleaseSpec;
impl crate::RegisterSpec for ReleaseSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`release::W`](W) writer structure"]
impl crate::Writable for ReleaseSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets RELEASE to value 0"]
impl crate::Resettable for ReleaseSpec {}
