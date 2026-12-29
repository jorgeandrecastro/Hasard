#[doc = "Register `T0LOAD` writer"]
pub type W = crate::W<T0loadSpec>;
#[doc = "Field `LOAD` writer - t0_load"]
pub type LoadW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl W {
    #[doc = "Bits 0:31 - t0_load"]
    #[inline(always)]
    pub fn load(&mut self) -> LoadW<'_, T0loadSpec> {
        LoadW::new(self, 0)
    }
}
#[doc = "TIMG_T0LOAD_REG.\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`t0load::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct T0loadSpec;
impl crate::RegisterSpec for T0loadSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`t0load::W`](W) writer structure"]
impl crate::Writable for T0loadSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets T0LOAD to value 0"]
impl crate::Resettable for T0loadSpec {}
