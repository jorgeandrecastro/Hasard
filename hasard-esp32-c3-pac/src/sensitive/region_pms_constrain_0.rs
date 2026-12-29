#[doc = "Register `REGION_PMS_CONSTRAIN_0` reader"]
pub type R = crate::R<RegionPmsConstrain0Spec>;
#[doc = "Register `REGION_PMS_CONSTRAIN_0` writer"]
pub type W = crate::W<RegionPmsConstrain0Spec>;
#[doc = "Field `REGION_PMS_CONSTRAIN_LOCK` reader - region_pms_constrain_lock"]
pub type RegionPmsConstrainLockR = crate::BitReader;
#[doc = "Field `REGION_PMS_CONSTRAIN_LOCK` writer - region_pms_constrain_lock"]
pub type RegionPmsConstrainLockW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - region_pms_constrain_lock"]
    #[inline(always)]
    pub fn region_pms_constrain_lock(&self) -> RegionPmsConstrainLockR {
        RegionPmsConstrainLockR::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - region_pms_constrain_lock"]
    #[inline(always)]
    pub fn region_pms_constrain_lock(&mut self) -> RegionPmsConstrainLockW<'_, RegionPmsConstrain0Spec> {
        RegionPmsConstrainLockW::new(self, 0)
    }
}
#[doc = "SENSITIVE_REGION_PMS_CONSTRAIN_0_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`region_pms_constrain_0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`region_pms_constrain_0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RegionPmsConstrain0Spec;
impl crate::RegisterSpec for RegionPmsConstrain0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`region_pms_constrain_0::R`](R) reader structure"]
impl crate::Readable for RegionPmsConstrain0Spec {}
#[doc = "`write(|w| ..)` method takes [`region_pms_constrain_0::W`](W) writer structure"]
impl crate::Writable for RegionPmsConstrain0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets REGION_PMS_CONSTRAIN_0 to value 0"]
impl crate::Resettable for RegionPmsConstrain0Spec {}
