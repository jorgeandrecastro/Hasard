#[doc = "Register `DESTROY` writer"]
pub type W = crate::W<DestroySpec>;
#[doc = "Field `DESTROY` writer - Set this bit to destroy XTS-AES result."]
pub type DestroyW<'a, REG> = crate::BitWriter<'a, REG>;
impl W {
    #[doc = "Bit 0 - Set this bit to destroy XTS-AES result."]
    #[inline(always)]
    pub fn destroy(&mut self) -> DestroyW<'_, DestroySpec> {
        DestroyW::new(self, 0)
    }
}
#[doc = "XTS-AES destroy register\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`destroy::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DestroySpec;
impl crate::RegisterSpec for DestroySpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`destroy::W`](W) writer structure"]
impl crate::Writable for DestroySpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DESTROY to value 0"]
impl crate::Resettable for DestroySpec {}
