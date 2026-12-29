#[doc = "Register `CORE_0_PIF_PMS_MONITOR_5` reader"]
pub type R = crate::R<Core0PifPmsMonitor5Spec>;
#[doc = "Field `CORE_0_PIF_PMS_MONITOR_NONWORD_VIOLATE_INTR` reader - core_0_pif_pms_monitor_nonword_violate_intr"]
pub type Core0PifPmsMonitorNonwordViolateIntrR = crate::BitReader;
#[doc = "Field `CORE_0_PIF_PMS_MONITOR_NONWORD_VIOLATE_STATUS_HSIZE` reader - core_0_pif_pms_monitor_nonword_violate_status_hsize"]
pub type Core0PifPmsMonitorNonwordViolateStatusHsizeR = crate::FieldReader;
#[doc = "Field `CORE_0_PIF_PMS_MONITOR_NONWORD_VIOLATE_STATUS_HWORLD` reader - core_0_pif_pms_monitor_nonword_violate_status_hworld"]
pub type Core0PifPmsMonitorNonwordViolateStatusHworldR = crate::FieldReader;
impl R {
    #[doc = "Bit 0 - core_0_pif_pms_monitor_nonword_violate_intr"]
    #[inline(always)]
    pub fn core_0_pif_pms_monitor_nonword_violate_intr(&self) -> Core0PifPmsMonitorNonwordViolateIntrR {
        Core0PifPmsMonitorNonwordViolateIntrR::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:2 - core_0_pif_pms_monitor_nonword_violate_status_hsize"]
    #[inline(always)]
    pub fn core_0_pif_pms_monitor_nonword_violate_status_hsize(&self) -> Core0PifPmsMonitorNonwordViolateStatusHsizeR {
        Core0PifPmsMonitorNonwordViolateStatusHsizeR::new(((self.bits >> 1) & 3) as u8)
    }
    #[doc = "Bits 3:4 - core_0_pif_pms_monitor_nonword_violate_status_hworld"]
    #[inline(always)]
    pub fn core_0_pif_pms_monitor_nonword_violate_status_hworld(
        &self,
    ) -> Core0PifPmsMonitorNonwordViolateStatusHworldR {
        Core0PifPmsMonitorNonwordViolateStatusHworldR::new(((self.bits >> 3) & 3) as u8)
    }
}
#[doc = "SENSITIVE_CORE_0_PIF_PMS_MONITOR_5_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_0_pif_pms_monitor_5::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Core0PifPmsMonitor5Spec;
impl crate::RegisterSpec for Core0PifPmsMonitor5Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`core_0_pif_pms_monitor_5::R`](R) reader structure"]
impl crate::Readable for Core0PifPmsMonitor5Spec {}
#[doc = "`reset()` method sets CORE_0_PIF_PMS_MONITOR_5 to value 0"]
impl crate::Resettable for Core0PifPmsMonitor5Spec {}
