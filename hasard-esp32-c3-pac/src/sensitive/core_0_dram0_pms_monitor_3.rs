#[doc = "Register `CORE_0_DRAM0_PMS_MONITOR_3` reader"]
pub type R = crate::R<Core0Dram0PmsMonitor3Spec>;
#[doc = "Field `CORE_0_DRAM0_PMS_MONITOR_VIOLATE_STATUS_WR` reader - core_0_dram0_pms_monitor_violate_status_wr"]
pub type Core0Dram0PmsMonitorViolateStatusWrR = crate::BitReader;
#[doc = "Field `CORE_0_DRAM0_PMS_MONITOR_VIOLATE_STATUS_BYTEEN` reader - core_0_dram0_pms_monitor_violate_status_byteen"]
pub type Core0Dram0PmsMonitorViolateStatusByteenR = crate::FieldReader;
impl R {
    #[doc = "Bit 0 - core_0_dram0_pms_monitor_violate_status_wr"]
    #[inline(always)]
    pub fn core_0_dram0_pms_monitor_violate_status_wr(&self) -> Core0Dram0PmsMonitorViolateStatusWrR {
        Core0Dram0PmsMonitorViolateStatusWrR::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:4 - core_0_dram0_pms_monitor_violate_status_byteen"]
    #[inline(always)]
    pub fn core_0_dram0_pms_monitor_violate_status_byteen(&self) -> Core0Dram0PmsMonitorViolateStatusByteenR {
        Core0Dram0PmsMonitorViolateStatusByteenR::new(((self.bits >> 1) & 0x0f) as u8)
    }
}
#[doc = "SENSITIVE_CORE_0_DRAM0_PMS_MONITOR_3_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_0_dram0_pms_monitor_3::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Core0Dram0PmsMonitor3Spec;
impl crate::RegisterSpec for Core0Dram0PmsMonitor3Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`core_0_dram0_pms_monitor_3::R`](R) reader structure"]
impl crate::Readable for Core0Dram0PmsMonitor3Spec {}
#[doc = "`reset()` method sets CORE_0_DRAM0_PMS_MONITOR_3 to value 0"]
impl crate::Resettable for Core0Dram0PmsMonitor3Spec {}
