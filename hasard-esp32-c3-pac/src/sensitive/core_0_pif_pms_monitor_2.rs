#[doc = "Register `CORE_0_PIF_PMS_MONITOR_2` reader"]
pub type R = crate::R<Core0PifPmsMonitor2Spec>;
#[doc = "Field `CORE_0_PIF_PMS_MONITOR_VIOLATE_INTR` reader - core_0_pif_pms_monitor_violate_intr"]
pub type Core0PifPmsMonitorViolateIntrR = crate::BitReader;
#[doc = "Field `CORE_0_PIF_PMS_MONITOR_VIOLATE_STATUS_HPORT_0` reader - core_0_pif_pms_monitor_violate_status_hport_0"]
pub type Core0PifPmsMonitorViolateStatusHport0R = crate::BitReader;
#[doc = "Field `CORE_0_PIF_PMS_MONITOR_VIOLATE_STATUS_HSIZE` reader - core_0_pif_pms_monitor_violate_status_hsize"]
pub type Core0PifPmsMonitorViolateStatusHsizeR = crate::FieldReader;
#[doc = "Field `CORE_0_PIF_PMS_MONITOR_VIOLATE_STATUS_HWRITE` reader - core_0_pif_pms_monitor_violate_status_hwrite"]
pub type Core0PifPmsMonitorViolateStatusHwriteR = crate::BitReader;
#[doc = "Field `CORE_0_PIF_PMS_MONITOR_VIOLATE_STATUS_HWORLD` reader - core_0_pif_pms_monitor_violate_status_hworld"]
pub type Core0PifPmsMonitorViolateStatusHworldR = crate::FieldReader;
impl R {
    #[doc = "Bit 0 - core_0_pif_pms_monitor_violate_intr"]
    #[inline(always)]
    pub fn core_0_pif_pms_monitor_violate_intr(&self) -> Core0PifPmsMonitorViolateIntrR {
        Core0PifPmsMonitorViolateIntrR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - core_0_pif_pms_monitor_violate_status_hport_0"]
    #[inline(always)]
    pub fn core_0_pif_pms_monitor_violate_status_hport_0(&self) -> Core0PifPmsMonitorViolateStatusHport0R {
        Core0PifPmsMonitorViolateStatusHport0R::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:4 - core_0_pif_pms_monitor_violate_status_hsize"]
    #[inline(always)]
    pub fn core_0_pif_pms_monitor_violate_status_hsize(&self) -> Core0PifPmsMonitorViolateStatusHsizeR {
        Core0PifPmsMonitorViolateStatusHsizeR::new(((self.bits >> 2) & 7) as u8)
    }
    #[doc = "Bit 5 - core_0_pif_pms_monitor_violate_status_hwrite"]
    #[inline(always)]
    pub fn core_0_pif_pms_monitor_violate_status_hwrite(&self) -> Core0PifPmsMonitorViolateStatusHwriteR {
        Core0PifPmsMonitorViolateStatusHwriteR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bits 6:7 - core_0_pif_pms_monitor_violate_status_hworld"]
    #[inline(always)]
    pub fn core_0_pif_pms_monitor_violate_status_hworld(&self) -> Core0PifPmsMonitorViolateStatusHworldR {
        Core0PifPmsMonitorViolateStatusHworldR::new(((self.bits >> 6) & 3) as u8)
    }
}
#[doc = "SENSITIVE_CORE_0_PIF_PMS_MONITOR_2_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_0_pif_pms_monitor_2::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Core0PifPmsMonitor2Spec;
impl crate::RegisterSpec for Core0PifPmsMonitor2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`core_0_pif_pms_monitor_2::R`](R) reader structure"]
impl crate::Readable for Core0PifPmsMonitor2Spec {}
#[doc = "`reset()` method sets CORE_0_PIF_PMS_MONITOR_2 to value 0"]
impl crate::Resettable for Core0PifPmsMonitor2Spec {}
