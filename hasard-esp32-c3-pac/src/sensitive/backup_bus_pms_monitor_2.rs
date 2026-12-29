#[doc = "Register `BACKUP_BUS_PMS_MONITOR_2` reader"]
pub type R = crate::R<BackupBusPmsMonitor2Spec>;
#[doc = "Field `BACKUP_BUS_PMS_MONITOR_VIOLATE_INTR` reader - backup_bus_pms_monitor_violate_intr"]
pub type BackupBusPmsMonitorViolateIntrR = crate::BitReader;
#[doc = "Field `BACKUP_BUS_PMS_MONITOR_VIOLATE_STATUS_HTRANS` reader - backup_bus_pms_monitor_violate_status_htrans"]
pub type BackupBusPmsMonitorViolateStatusHtransR = crate::FieldReader;
#[doc = "Field `BACKUP_BUS_PMS_MONITOR_VIOLATE_STATUS_HSIZE` reader - backup_bus_pms_monitor_violate_status_hsize"]
pub type BackupBusPmsMonitorViolateStatusHsizeR = crate::FieldReader;
#[doc = "Field `BACKUP_BUS_PMS_MONITOR_VIOLATE_STATUS_HWRITE` reader - backup_bus_pms_monitor_violate_status_hwrite"]
pub type BackupBusPmsMonitorViolateStatusHwriteR = crate::BitReader;
impl R {
    #[doc = "Bit 0 - backup_bus_pms_monitor_violate_intr"]
    #[inline(always)]
    pub fn backup_bus_pms_monitor_violate_intr(&self) -> BackupBusPmsMonitorViolateIntrR {
        BackupBusPmsMonitorViolateIntrR::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:2 - backup_bus_pms_monitor_violate_status_htrans"]
    #[inline(always)]
    pub fn backup_bus_pms_monitor_violate_status_htrans(&self) -> BackupBusPmsMonitorViolateStatusHtransR {
        BackupBusPmsMonitorViolateStatusHtransR::new(((self.bits >> 1) & 3) as u8)
    }
    #[doc = "Bits 3:5 - backup_bus_pms_monitor_violate_status_hsize"]
    #[inline(always)]
    pub fn backup_bus_pms_monitor_violate_status_hsize(&self) -> BackupBusPmsMonitorViolateStatusHsizeR {
        BackupBusPmsMonitorViolateStatusHsizeR::new(((self.bits >> 3) & 7) as u8)
    }
    #[doc = "Bit 6 - backup_bus_pms_monitor_violate_status_hwrite"]
    #[inline(always)]
    pub fn backup_bus_pms_monitor_violate_status_hwrite(&self) -> BackupBusPmsMonitorViolateStatusHwriteR {
        BackupBusPmsMonitorViolateStatusHwriteR::new(((self.bits >> 6) & 1) != 0)
    }
}
#[doc = "SENSITIVE_BACKUP_BUS_PMS_MONITOR_2_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`backup_bus_pms_monitor_2::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct BackupBusPmsMonitor2Spec;
impl crate::RegisterSpec for BackupBusPmsMonitor2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`backup_bus_pms_monitor_2::R`](R) reader structure"]
impl crate::Readable for BackupBusPmsMonitor2Spec {}
#[doc = "`reset()` method sets BACKUP_BUS_PMS_MONITOR_2 to value 0"]
impl crate::Resettable for BackupBusPmsMonitor2Spec {}
