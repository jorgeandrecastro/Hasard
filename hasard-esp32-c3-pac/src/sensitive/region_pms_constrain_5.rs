#[doc = "Register `REGION_PMS_CONSTRAIN_5` reader"]
pub type R = crate::R<RegionPmsConstrain5Spec>;
#[doc = "Register `REGION_PMS_CONSTRAIN_5` writer"]
pub type W = crate::W<RegionPmsConstrain5Spec>;
#[doc = "Field `REGION_PMS_CONSTRAIN_ADDR_2` reader - region_pms_constrain_addr_2"]
pub type RegionPmsConstrainAddr2R = crate::FieldReader<u32>;
#[doc = "Field `REGION_PMS_CONSTRAIN_ADDR_2` writer - region_pms_constrain_addr_2"]
pub type RegionPmsConstrainAddr2W<'a, REG> = crate::FieldWriter<'a, REG, 30, u32>;
impl R {
    #[doc = "Bits 0:29 - region_pms_constrain_addr_2"]
    #[inline(always)]
    pub fn region_pms_constrain_addr_2(&self) -> RegionPmsConstrainAddr2R {
        RegionPmsConstrainAddr2R::new(self.bits & 0x3fff_ffff)
    }
}
impl W {
    #[doc = "Bits 0:29 - region_pms_constrain_addr_2"]
    #[inline(always)]
    pub fn region_pms_constrain_addr_2(&mut self) -> RegionPmsConstrainAddr2W<'_, RegionPmsConstrain5Spec> {
        RegionPmsConstrainAddr2W::new(self, 0)
    }
}
#[doc = "SENSITIVE_REGION_PMS_CONSTRAIN_5_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`region_pms_constrain_5::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`region_pms_constrain_5::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RegionPmsConstrain5Spec;
impl crate::RegisterSpec for RegionPmsConstrain5Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`region_pms_constrain_5::R`](R) reader structure"]
impl crate::Readable for RegionPmsConstrain5Spec {}
#[doc = "`write(|w| ..)` method takes [`region_pms_constrain_5::W`](W) writer structure"]
impl crate::Writable for RegionPmsConstrain5Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets REGION_PMS_CONSTRAIN_5 to value 0"]
impl crate::Resettable for RegionPmsConstrain5Spec {}
