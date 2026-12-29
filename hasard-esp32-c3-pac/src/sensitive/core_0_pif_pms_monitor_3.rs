#[doc = "Register `CORE_0_PIF_PMS_MONITOR_3` reader"]
pub type R = crate::R<Core0PifPmsMonitor3Spec>;
#[doc = "Field `CORE_0_PIF_PMS_MONITOR_VIOLATE_STATUS_HADDR` reader - core_0_pif_pms_monitor_violate_status_haddr"]
pub type Core0PifPmsMonitorViolateStatusHaddrR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - core_0_pif_pms_monitor_violate_status_haddr"]
    #[inline(always)]
    pub fn core_0_pif_pms_monitor_violate_status_haddr(&self) -> Core0PifPmsMonitorViolateStatusHaddrR {
        Core0PifPmsMonitorViolateStatusHaddrR::new(self.bits)
    }
}
#[doc = "SENSITIVE_CORE_0_PIF_PMS_MONITOR_3_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_0_pif_pms_monitor_3::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Core0PifPmsMonitor3Spec;
impl crate::RegisterSpec for Core0PifPmsMonitor3Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`core_0_pif_pms_monitor_3::R`](R) reader structure"]
impl crate::Readable for Core0PifPmsMonitor3Spec {}
#[doc = "`reset()` method sets CORE_0_PIF_PMS_MONITOR_3 to value 0"]
impl crate::Resettable for Core0PifPmsMonitor3Spec {}
