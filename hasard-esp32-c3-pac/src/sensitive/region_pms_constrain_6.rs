#[doc = "Register `REGION_PMS_CONSTRAIN_6` reader"]
pub type R = crate::R<RegionPmsConstrain6Spec>;
#[doc = "Register `REGION_PMS_CONSTRAIN_6` writer"]
pub type W = crate::W<RegionPmsConstrain6Spec>;
#[doc = "Field `REGION_PMS_CONSTRAIN_ADDR_3` reader - region_pms_constrain_addr_3"]
pub type RegionPmsConstrainAddr3R = crate::FieldReader<u32>;
#[doc = "Field `REGION_PMS_CONSTRAIN_ADDR_3` writer - region_pms_constrain_addr_3"]
pub type RegionPmsConstrainAddr3W<'a, REG> = crate::FieldWriter<'a, REG, 30, u32>;
impl R {
    #[doc = "Bits 0:29 - region_pms_constrain_addr_3"]
    #[inline(always)]
    pub fn region_pms_constrain_addr_3(&self) -> RegionPmsConstrainAddr3R {
        RegionPmsConstrainAddr3R::new(self.bits & 0x3fff_ffff)
    }
}
impl W {
    #[doc = "Bits 0:29 - region_pms_constrain_addr_3"]
    #[inline(always)]
    pub fn region_pms_constrain_addr_3(&mut self) -> RegionPmsConstrainAddr3W<'_, RegionPmsConstrain6Spec> {
        RegionPmsConstrainAddr3W::new(self, 0)
    }
}
#[doc = "SENSITIVE_REGION_PMS_CONSTRAIN_6_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`region_pms_constrain_6::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`region_pms_constrain_6::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RegionPmsConstrain6Spec;
impl crate::RegisterSpec for RegionPmsConstrain6Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`region_pms_constrain_6::R`](R) reader structure"]
impl crate::Readable for RegionPmsConstrain6Spec {}
#[doc = "`write(|w| ..)` method takes [`region_pms_constrain_6::W`](W) writer structure"]
impl crate::Writable for RegionPmsConstrain6Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets REGION_PMS_CONSTRAIN_6 to value 0"]
impl crate::Resettable for RegionPmsConstrain6Spec {}
