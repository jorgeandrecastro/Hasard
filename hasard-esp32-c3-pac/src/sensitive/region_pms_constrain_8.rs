#[doc = "Register `REGION_PMS_CONSTRAIN_8` reader"]
pub type R = crate::R<RegionPmsConstrain8Spec>;
#[doc = "Register `REGION_PMS_CONSTRAIN_8` writer"]
pub type W = crate::W<RegionPmsConstrain8Spec>;
#[doc = "Field `REGION_PMS_CONSTRAIN_ADDR_5` reader - region_pms_constrain_addr_5"]
pub type RegionPmsConstrainAddr5R = crate::FieldReader<u32>;
#[doc = "Field `REGION_PMS_CONSTRAIN_ADDR_5` writer - region_pms_constrain_addr_5"]
pub type RegionPmsConstrainAddr5W<'a, REG> = crate::FieldWriter<'a, REG, 30, u32>;
impl R {
    #[doc = "Bits 0:29 - region_pms_constrain_addr_5"]
    #[inline(always)]
    pub fn region_pms_constrain_addr_5(&self) -> RegionPmsConstrainAddr5R {
        RegionPmsConstrainAddr5R::new(self.bits & 0x3fff_ffff)
    }
}
impl W {
    #[doc = "Bits 0:29 - region_pms_constrain_addr_5"]
    #[inline(always)]
    pub fn region_pms_constrain_addr_5(&mut self) -> RegionPmsConstrainAddr5W<'_, RegionPmsConstrain8Spec> {
        RegionPmsConstrainAddr5W::new(self, 0)
    }
}
#[doc = "SENSITIVE_REGION_PMS_CONSTRAIN_8_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`region_pms_constrain_8::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`region_pms_constrain_8::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RegionPmsConstrain8Spec;
impl crate::RegisterSpec for RegionPmsConstrain8Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`region_pms_constrain_8::R`](R) reader structure"]
impl crate::Readable for RegionPmsConstrain8Spec {}
#[doc = "`write(|w| ..)` method takes [`region_pms_constrain_8::W`](W) writer structure"]
impl crate::Writable for RegionPmsConstrain8Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets REGION_PMS_CONSTRAIN_8 to value 0"]
impl crate::Resettable for RegionPmsConstrain8Spec {}
