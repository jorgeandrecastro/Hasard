#[doc = "Register `CORE_X_IRAM0_PMS_CONSTRAIN_0` reader"]
pub type R = crate::R<CoreXIram0PmsConstrain0Spec>;
#[doc = "Register `CORE_X_IRAM0_PMS_CONSTRAIN_0` writer"]
pub type W = crate::W<CoreXIram0PmsConstrain0Spec>;
#[doc = "Field `CORE_X_IRAM0_PMS_CONSTRAIN_LOCK` reader - core_x_iram0_pms_constrain_lock"]
pub type CoreXIram0PmsConstrainLockR = crate::BitReader;
#[doc = "Field `CORE_X_IRAM0_PMS_CONSTRAIN_LOCK` writer - core_x_iram0_pms_constrain_lock"]
pub type CoreXIram0PmsConstrainLockW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - core_x_iram0_pms_constrain_lock"]
    #[inline(always)]
    pub fn core_x_iram0_pms_constrain_lock(&self) -> CoreXIram0PmsConstrainLockR {
        CoreXIram0PmsConstrainLockR::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - core_x_iram0_pms_constrain_lock"]
    #[inline(always)]
    pub fn core_x_iram0_pms_constrain_lock(&mut self) -> CoreXIram0PmsConstrainLockW<'_, CoreXIram0PmsConstrain0Spec> {
        CoreXIram0PmsConstrainLockW::new(self, 0)
    }
}
#[doc = "SENSITIVE_CORE_X_IRAM0_PMS_CONSTRAIN_0_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_x_iram0_pms_constrain_0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`core_x_iram0_pms_constrain_0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CoreXIram0PmsConstrain0Spec;
impl crate::RegisterSpec for CoreXIram0PmsConstrain0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`core_x_iram0_pms_constrain_0::R`](R) reader structure"]
impl crate::Readable for CoreXIram0PmsConstrain0Spec {}
#[doc = "`write(|w| ..)` method takes [`core_x_iram0_pms_constrain_0::W`](W) writer structure"]
impl crate::Writable for CoreXIram0PmsConstrain0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CORE_X_IRAM0_PMS_CONSTRAIN_0 to value 0"]
impl crate::Resettable for CoreXIram0PmsConstrain0Spec {}
