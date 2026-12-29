#[doc = "Register `CORE_0_PIF_PMS_CONSTRAIN_0` reader"]
pub type R = crate::R<Core0PifPmsConstrain0Spec>;
#[doc = "Register `CORE_0_PIF_PMS_CONSTRAIN_0` writer"]
pub type W = crate::W<Core0PifPmsConstrain0Spec>;
#[doc = "Field `CORE_0_PIF_PMS_CONSTRAIN_LOCK` reader - core_0_pif_pms_constrain_lock"]
pub type Core0PifPmsConstrainLockR = crate::BitReader;
#[doc = "Field `CORE_0_PIF_PMS_CONSTRAIN_LOCK` writer - core_0_pif_pms_constrain_lock"]
pub type Core0PifPmsConstrainLockW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - core_0_pif_pms_constrain_lock"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_lock(&self) -> Core0PifPmsConstrainLockR {
        Core0PifPmsConstrainLockR::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - core_0_pif_pms_constrain_lock"]
    #[inline(always)]
    pub fn core_0_pif_pms_constrain_lock(&mut self) -> Core0PifPmsConstrainLockW<'_, Core0PifPmsConstrain0Spec> {
        Core0PifPmsConstrainLockW::new(self, 0)
    }
}
#[doc = "SENSITIVE_CORE_0_PIF_PMS_CONSTRAIN_0_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_0_pif_pms_constrain_0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`core_0_pif_pms_constrain_0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Core0PifPmsConstrain0Spec;
impl crate::RegisterSpec for Core0PifPmsConstrain0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`core_0_pif_pms_constrain_0::R`](R) reader structure"]
impl crate::Readable for Core0PifPmsConstrain0Spec {}
#[doc = "`write(|w| ..)` method takes [`core_0_pif_pms_constrain_0::W`](W) writer structure"]
impl crate::Writable for Core0PifPmsConstrain0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CORE_0_PIF_PMS_CONSTRAIN_0 to value 0"]
impl crate::Resettable for Core0PifPmsConstrain0Spec {}
