#[doc = "Register `BACKUP_BUS_PMS_MONITOR_3` reader"]
pub type R = crate::R<BackupBusPmsMonitor3Spec>;
#[doc = "Field `BACKUP_BUS_PMS_MONITOR_VIOLATE_HADDR` reader - backup_bus_pms_monitor_violate_haddr"]
pub type BackupBusPmsMonitorViolateHaddrR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - backup_bus_pms_monitor_violate_haddr"]
    #[inline(always)]
    pub fn backup_bus_pms_monitor_violate_haddr(&self) -> BackupBusPmsMonitorViolateHaddrR {
        BackupBusPmsMonitorViolateHaddrR::new(self.bits)
    }
}
#[doc = "SENSITIVE_BACKUP_BUS_PMS_MONITOR_3_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`backup_bus_pms_monitor_3::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct BackupBusPmsMonitor3Spec;
impl crate::RegisterSpec for BackupBusPmsMonitor3Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`backup_bus_pms_monitor_3::R`](R) reader structure"]
impl crate::Readable for BackupBusPmsMonitor3Spec {}
#[doc = "`reset()` method sets BACKUP_BUS_PMS_MONITOR_3 to value 0"]
impl crate::Resettable for BackupBusPmsMonitor3Spec {}
