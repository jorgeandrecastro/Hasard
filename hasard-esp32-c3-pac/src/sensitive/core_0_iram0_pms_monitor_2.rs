#[doc = "Register `CORE_0_IRAM0_PMS_MONITOR_2` reader"]
pub type R = crate::R<Core0Iram0PmsMonitor2Spec>;
#[doc = "Field `CORE_0_IRAM0_PMS_MONITOR_VIOLATE_INTR` reader - core_0_iram0_pms_monitor_violate_intr"]
pub type Core0Iram0PmsMonitorViolateIntrR = crate::BitReader;
#[doc = "Field `CORE_0_IRAM0_PMS_MONITOR_VIOLATE_STATUS_WR` reader - core_0_iram0_pms_monitor_violate_status_wr"]
pub type Core0Iram0PmsMonitorViolateStatusWrR = crate::BitReader;
#[doc = "Field `CORE_0_IRAM0_PMS_MONITOR_VIOLATE_STATUS_LOADSTORE` reader - core_0_iram0_pms_monitor_violate_status_loadstore"]
pub type Core0Iram0PmsMonitorViolateStatusLoadstoreR = crate::BitReader;
#[doc = "Field `CORE_0_IRAM0_PMS_MONITOR_VIOLATE_STATUS_WORLD` reader - core_0_iram0_pms_monitor_violate_status_world"]
pub type Core0Iram0PmsMonitorViolateStatusWorldR = crate::FieldReader;
#[doc = "Field `CORE_0_IRAM0_PMS_MONITOR_VIOLATE_STATUS_ADDR` reader - core_0_iram0_pms_monitor_violate_status_addr"]
pub type Core0Iram0PmsMonitorViolateStatusAddrR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bit 0 - core_0_iram0_pms_monitor_violate_intr"]
    #[inline(always)]
    pub fn core_0_iram0_pms_monitor_violate_intr(&self) -> Core0Iram0PmsMonitorViolateIntrR {
        Core0Iram0PmsMonitorViolateIntrR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - core_0_iram0_pms_monitor_violate_status_wr"]
    #[inline(always)]
    pub fn core_0_iram0_pms_monitor_violate_status_wr(&self) -> Core0Iram0PmsMonitorViolateStatusWrR {
        Core0Iram0PmsMonitorViolateStatusWrR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - core_0_iram0_pms_monitor_violate_status_loadstore"]
    #[inline(always)]
    pub fn core_0_iram0_pms_monitor_violate_status_loadstore(&self) -> Core0Iram0PmsMonitorViolateStatusLoadstoreR {
        Core0Iram0PmsMonitorViolateStatusLoadstoreR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bits 3:4 - core_0_iram0_pms_monitor_violate_status_world"]
    #[inline(always)]
    pub fn core_0_iram0_pms_monitor_violate_status_world(&self) -> Core0Iram0PmsMonitorViolateStatusWorldR {
        Core0Iram0PmsMonitorViolateStatusWorldR::new(((self.bits >> 3) & 3) as u8)
    }
    #[doc = "Bits 5:28 - core_0_iram0_pms_monitor_violate_status_addr"]
    #[inline(always)]
    pub fn core_0_iram0_pms_monitor_violate_status_addr(&self) -> Core0Iram0PmsMonitorViolateStatusAddrR {
        Core0Iram0PmsMonitorViolateStatusAddrR::new((self.bits >> 5) & 0x00ff_ffff)
    }
}
#[doc = "SENSITIVE_CORE_0_IRAM0_PMS_MONITOR_2_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_0_iram0_pms_monitor_2::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Core0Iram0PmsMonitor2Spec;
impl crate::RegisterSpec for Core0Iram0PmsMonitor2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`core_0_iram0_pms_monitor_2::R`](R) reader structure"]
impl crate::Readable for Core0Iram0PmsMonitor2Spec {}
#[doc = "`reset()` method sets CORE_0_IRAM0_PMS_MONITOR_2 to value 0"]
impl crate::Resettable for Core0Iram0PmsMonitor2Spec {}
