#[doc = "Register `core_cfg21` writer"]
pub type W = crate::W<CoreCfg21Spec>;
#[doc = "Field `np_int_clr1` writer - "]
pub type NpIntClr1W<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl W {
    #[doc = "Bits 0:31"]
    #[inline(always)]
    pub fn np_int_clr1(&mut self) -> NpIntClr1W<'_, CoreCfg21Spec> {
        NpIntClr1W::new(self, 0)
    }
}
#[doc = "core_cfg21 register\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`core_cfg21::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CoreCfg21Spec;
impl crate::RegisterSpec for CoreCfg21Spec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`core_cfg21::W`](W) writer structure"]
impl crate::Writable for CoreCfg21Spec {
    type Safety = crate::Unsafe;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0xffff_ffff;
}
#[doc = "`reset()` method sets core_cfg21 to value 0"]
impl crate::Resettable for CoreCfg21Spec {}
