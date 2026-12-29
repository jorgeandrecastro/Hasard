#[doc = "Register `REGION_PMS_CONSTRAIN_10` reader"]
pub type R = crate::R<RegionPmsConstrain10Spec>;
#[doc = "Register `REGION_PMS_CONSTRAIN_10` writer"]
pub type W = crate::W<RegionPmsConstrain10Spec>;
#[doc = "Field `REGION_PMS_CONSTRAIN_ADDR_7` reader - region_pms_constrain_addr_7"]
pub type RegionPmsConstrainAddr7R = crate::FieldReader<u32>;
#[doc = "Field `REGION_PMS_CONSTRAIN_ADDR_7` writer - region_pms_constrain_addr_7"]
pub type RegionPmsConstrainAddr7W<'a, REG> = crate::FieldWriter<'a, REG, 30, u32>;
impl R {
    #[doc = "Bits 0:29 - region_pms_constrain_addr_7"]
    #[inline(always)]
    pub fn region_pms_constrain_addr_7(&self) -> RegionPmsConstrainAddr7R {
        RegionPmsConstrainAddr7R::new(self.bits & 0x3fff_ffff)
    }
}
impl W {
    #[doc = "Bits 0:29 - region_pms_constrain_addr_7"]
    #[inline(always)]
    pub fn region_pms_constrain_addr_7(&mut self) -> RegionPmsConstrainAddr7W<'_, RegionPmsConstrain10Spec> {
        RegionPmsConstrainAddr7W::new(self, 0)
    }
}
#[doc = "SENSITIVE_REGION_PMS_CONSTRAIN_10_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`region_pms_constrain_10::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`region_pms_constrain_10::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RegionPmsConstrain10Spec;
impl crate::RegisterSpec for RegionPmsConstrain10Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`region_pms_constrain_10::R`](R) reader structure"]
impl crate::Readable for RegionPmsConstrain10Spec {}
#[doc = "`write(|w| ..)` method takes [`region_pms_constrain_10::W`](W) writer structure"]
impl crate::Writable for RegionPmsConstrain10Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets REGION_PMS_CONSTRAIN_10 to value 0"]
impl crate::Resettable for RegionPmsConstrain10Spec {}
