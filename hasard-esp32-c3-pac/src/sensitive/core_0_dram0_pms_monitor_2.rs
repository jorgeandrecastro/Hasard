#[doc = "Register `CORE_0_DRAM0_PMS_MONITOR_2` reader"]
pub type R = crate::R<Core0Dram0PmsMonitor2Spec>;
#[doc = "Field `CORE_0_DRAM0_PMS_MONITOR_VIOLATE_INTR` reader - core_0_dram0_pms_monitor_violate_intr"]
pub type Core0Dram0PmsMonitorViolateIntrR = crate::BitReader;
#[doc = "Field `CORE_0_DRAM0_PMS_MONITOR_VIOLATE_STATUS_LOCK` reader - core_0_dram0_pms_monitor_violate_status_lock"]
pub type Core0Dram0PmsMonitorViolateStatusLockR = crate::BitReader;
#[doc = "Field `CORE_0_DRAM0_PMS_MONITOR_VIOLATE_STATUS_WORLD` reader - core_0_dram0_pms_monitor_violate_status_world"]
pub type Core0Dram0PmsMonitorViolateStatusWorldR = crate::FieldReader;
#[doc = "Field `CORE_0_DRAM0_PMS_MONITOR_VIOLATE_STATUS_ADDR` reader - core_0_dram0_pms_monitor_violate_status_addr"]
pub type Core0Dram0PmsMonitorViolateStatusAddrR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bit 0 - core_0_dram0_pms_monitor_violate_intr"]
    #[inline(always)]
    pub fn core_0_dram0_pms_monitor_violate_intr(&self) -> Core0Dram0PmsMonitorViolateIntrR {
        Core0Dram0PmsMonitorViolateIntrR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - core_0_dram0_pms_monitor_violate_status_lock"]
    #[inline(always)]
    pub fn core_0_dram0_pms_monitor_violate_status_lock(&self) -> Core0Dram0PmsMonitorViolateStatusLockR {
        Core0Dram0PmsMonitorViolateStatusLockR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:3 - core_0_dram0_pms_monitor_violate_status_world"]
    #[inline(always)]
    pub fn core_0_dram0_pms_monitor_violate_status_world(&self) -> Core0Dram0PmsMonitorViolateStatusWorldR {
        Core0Dram0PmsMonitorViolateStatusWorldR::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bits 4:27 - core_0_dram0_pms_monitor_violate_status_addr"]
    #[inline(always)]
    pub fn core_0_dram0_pms_monitor_violate_status_addr(&self) -> Core0Dram0PmsMonitorViolateStatusAddrR {
        Core0Dram0PmsMonitorViolateStatusAddrR::new((self.bits >> 4) & 0x00ff_ffff)
    }
}
#[doc = "SENSITIVE_CORE_0_DRAM0_PMS_MONITOR_2_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_0_dram0_pms_monitor_2::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Core0Dram0PmsMonitor2Spec;
impl crate::RegisterSpec for Core0Dram0PmsMonitor2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`core_0_dram0_pms_monitor_2::R`](R) reader structure"]
impl crate::Readable for Core0Dram0PmsMonitor2Spec {}
#[doc = "`reset()` method sets CORE_0_DRAM0_PMS_MONITOR_2 to value 0"]
impl crate::Resettable for Core0Dram0PmsMonitor2Spec {}
