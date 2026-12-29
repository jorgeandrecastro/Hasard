#[doc = "Register `REGION_PMS_CONSTRAIN_3` reader"]
pub type R = crate::R<RegionPmsConstrain3Spec>;
#[doc = "Register `REGION_PMS_CONSTRAIN_3` writer"]
pub type W = crate::W<RegionPmsConstrain3Spec>;
#[doc = "Field `REGION_PMS_CONSTRAIN_ADDR_0` reader - region_pms_constrain_addr_0"]
pub type RegionPmsConstrainAddr0R = crate::FieldReader<u32>;
#[doc = "Field `REGION_PMS_CONSTRAIN_ADDR_0` writer - region_pms_constrain_addr_0"]
pub type RegionPmsConstrainAddr0W<'a, REG> = crate::FieldWriter<'a, REG, 30, u32>;
impl R {
    #[doc = "Bits 0:29 - region_pms_constrain_addr_0"]
    #[inline(always)]
    pub fn region_pms_constrain_addr_0(&self) -> RegionPmsConstrainAddr0R {
        RegionPmsConstrainAddr0R::new(self.bits & 0x3fff_ffff)
    }
}
impl W {
    #[doc = "Bits 0:29 - region_pms_constrain_addr_0"]
    #[inline(always)]
    pub fn region_pms_constrain_addr_0(&mut self) -> RegionPmsConstrainAddr0W<'_, RegionPmsConstrain3Spec> {
        RegionPmsConstrainAddr0W::new(self, 0)
    }
}
#[doc = "SENSITIVE_REGION_PMS_CONSTRAIN_3_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`region_pms_constrain_3::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`region_pms_constrain_3::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RegionPmsConstrain3Spec;
impl crate::RegisterSpec for RegionPmsConstrain3Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`region_pms_constrain_3::R`](R) reader structure"]
impl crate::Readable for RegionPmsConstrain3Spec {}
#[doc = "`write(|w| ..)` method takes [`region_pms_constrain_3::W`](W) writer structure"]
impl crate::Writable for RegionPmsConstrain3Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets REGION_PMS_CONSTRAIN_3 to value 0"]
impl crate::Resettable for RegionPmsConstrain3Spec {}
