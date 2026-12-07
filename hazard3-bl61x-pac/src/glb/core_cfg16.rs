#[doc = "Register `core_cfg16` reader"]
pub type R = crate::R<CoreCfg16Spec>;
#[doc = "Register `core_cfg16` writer"]
pub type W = crate::W<CoreCfg16Spec>;
#[doc = "Field `np_int_sta0` reader - "]
pub type NpIntSta0R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31"]
    #[inline(always)]
    pub fn np_int_sta0(&self) -> NpIntSta0R {
        NpIntSta0R::new(self.bits)
    }
}
impl W {}
#[doc = "core_cfg16 register\n\nYou can [`read`](crate::Reg::read) this register and get [`core_cfg16::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`core_cfg16::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CoreCfg16Spec;
impl crate::RegisterSpec for CoreCfg16Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`core_cfg16::R`](R) reader structure"]
impl crate::Readable for CoreCfg16Spec {}
#[doc = "`write(|w| ..)` method takes [`core_cfg16::W`](W) writer structure"]
impl crate::Writable for CoreCfg16Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets core_cfg16 to value 0"]
impl crate::Resettable for CoreCfg16Spec {}
