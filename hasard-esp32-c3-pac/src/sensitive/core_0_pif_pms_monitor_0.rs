#[doc = "Register `CORE_0_PIF_PMS_MONITOR_0` reader"]
pub type R = crate::R<Core0PifPmsMonitor0Spec>;
#[doc = "Register `CORE_0_PIF_PMS_MONITOR_0` writer"]
pub type W = crate::W<Core0PifPmsMonitor0Spec>;
#[doc = "Field `CORE_0_PIF_PMS_MONITOR_LOCK` reader - core_0_pif_pms_monitor_lock"]
pub type Core0PifPmsMonitorLockR = crate::BitReader;
#[doc = "Field `CORE_0_PIF_PMS_MONITOR_LOCK` writer - core_0_pif_pms_monitor_lock"]
pub type Core0PifPmsMonitorLockW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - core_0_pif_pms_monitor_lock"]
    #[inline(always)]
    pub fn core_0_pif_pms_monitor_lock(&self) -> Core0PifPmsMonitorLockR {
        Core0PifPmsMonitorLockR::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - core_0_pif_pms_monitor_lock"]
    #[inline(always)]
    pub fn core_0_pif_pms_monitor_lock(&mut self) -> Core0PifPmsMonitorLockW<'_, Core0PifPmsMonitor0Spec> {
        Core0PifPmsMonitorLockW::new(self, 0)
    }
}
#[doc = "SENSITIVE_CORE_0_PIF_PMS_MONITOR_0_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_0_pif_pms_monitor_0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`core_0_pif_pms_monitor_0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Core0PifPmsMonitor0Spec;
impl crate::RegisterSpec for Core0PifPmsMonitor0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`core_0_pif_pms_monitor_0::R`](R) reader structure"]
impl crate::Readable for Core0PifPmsMonitor0Spec {}
#[doc = "`write(|w| ..)` method takes [`core_0_pif_pms_monitor_0::W`](W) writer structure"]
impl crate::Writable for Core0PifPmsMonitor0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CORE_0_PIF_PMS_MONITOR_0 to value 0"]
impl crate::Resettable for Core0PifPmsMonitor0Spec {}
