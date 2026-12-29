#[doc = "Register `REGION_PMS_CONSTRAIN_4` reader"]
pub type R = crate::R<RegionPmsConstrain4Spec>;
#[doc = "Register `REGION_PMS_CONSTRAIN_4` writer"]
pub type W = crate::W<RegionPmsConstrain4Spec>;
#[doc = "Field `REGION_PMS_CONSTRAIN_ADDR_1` reader - region_pms_constrain_addr_1"]
pub type RegionPmsConstrainAddr1R = crate::FieldReader<u32>;
#[doc = "Field `REGION_PMS_CONSTRAIN_ADDR_1` writer - region_pms_constrain_addr_1"]
pub type RegionPmsConstrainAddr1W<'a, REG> = crate::FieldWriter<'a, REG, 30, u32>;
impl R {
    #[doc = "Bits 0:29 - region_pms_constrain_addr_1"]
    #[inline(always)]
    pub fn region_pms_constrain_addr_1(&self) -> RegionPmsConstrainAddr1R {
        RegionPmsConstrainAddr1R::new(self.bits & 0x3fff_ffff)
    }
}
impl W {
    #[doc = "Bits 0:29 - region_pms_constrain_addr_1"]
    #[inline(always)]
    pub fn region_pms_constrain_addr_1(&mut self) -> RegionPmsConstrainAddr1W<'_, RegionPmsConstrain4Spec> {
        RegionPmsConstrainAddr1W::new(self, 0)
    }
}
#[doc = "SENSITIVE_REGION_PMS_CONSTRAIN_4_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`region_pms_constrain_4::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`region_pms_constrain_4::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RegionPmsConstrain4Spec;
impl crate::RegisterSpec for RegionPmsConstrain4Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`region_pms_constrain_4::R`](R) reader structure"]
impl crate::Readable for RegionPmsConstrain4Spec {}
#[doc = "`write(|w| ..)` method takes [`region_pms_constrain_4::W`](W) writer structure"]
impl crate::Writable for RegionPmsConstrain4Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets REGION_PMS_CONSTRAIN_4 to value 0"]
impl crate::Resettable for RegionPmsConstrain4Spec {}
