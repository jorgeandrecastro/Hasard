#[doc = "Register `bmx_cfg6` reader"]
pub type R = crate::R<BmxCfg6Spec>;
#[doc = "Register `bmx_cfg6` writer"]
pub type W = crate::W<BmxCfg6Spec>;
#[doc = "Field `sts_mcu_berr_addr` reader - "]
pub type StsMcuBerrAddrR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31"]
    #[inline(always)]
    pub fn sts_mcu_berr_addr(&self) -> StsMcuBerrAddrR {
        StsMcuBerrAddrR::new(self.bits)
    }
}
impl W {}
#[doc = "bmx_cfg6 register\n\nYou can [`read`](crate::Reg::read) this register and get [`bmx_cfg6::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bmx_cfg6::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct BmxCfg6Spec;
impl crate::RegisterSpec for BmxCfg6Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`bmx_cfg6::R`](R) reader structure"]
impl crate::Readable for BmxCfg6Spec {}
#[doc = "`write(|w| ..)` method takes [`bmx_cfg6::W`](W) writer structure"]
impl crate::Writable for BmxCfg6Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets bmx_cfg6 to value 0"]
impl crate::Resettable for BmxCfg6Spec {}
