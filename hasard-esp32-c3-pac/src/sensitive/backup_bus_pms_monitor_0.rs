#[doc = "Register `BACKUP_BUS_PMS_MONITOR_0` reader"]
pub type R = crate::R<BackupBusPmsMonitor0Spec>;
#[doc = "Register `BACKUP_BUS_PMS_MONITOR_0` writer"]
pub type W = crate::W<BackupBusPmsMonitor0Spec>;
#[doc = "Field `BACKUP_BUS_PMS_MONITOR_LOCK` reader - backup_bus_pms_monitor_lock"]
pub type BackupBusPmsMonitorLockR = crate::BitReader;
#[doc = "Field `BACKUP_BUS_PMS_MONITOR_LOCK` writer - backup_bus_pms_monitor_lock"]
pub type BackupBusPmsMonitorLockW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - backup_bus_pms_monitor_lock"]
    #[inline(always)]
    pub fn backup_bus_pms_monitor_lock(&self) -> BackupBusPmsMonitorLockR {
        BackupBusPmsMonitorLockR::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - backup_bus_pms_monitor_lock"]
    #[inline(always)]
    pub fn backup_bus_pms_monitor_lock(&mut self) -> BackupBusPmsMonitorLockW<'_, BackupBusPmsMonitor0Spec> {
        BackupBusPmsMonitorLockW::new(self, 0)
    }
}
#[doc = "SENSITIVE_BACKUP_BUS_PMS_MONITOR_0_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`backup_bus_pms_monitor_0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`backup_bus_pms_monitor_0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct BackupBusPmsMonitor0Spec;
impl crate::RegisterSpec for BackupBusPmsMonitor0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`backup_bus_pms_monitor_0::R`](R) reader structure"]
impl crate::Readable for BackupBusPmsMonitor0Spec {}
#[doc = "`write(|w| ..)` method takes [`backup_bus_pms_monitor_0::W`](W) writer structure"]
impl crate::Writable for BackupBusPmsMonitor0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets BACKUP_BUS_PMS_MONITOR_0 to value 0"]
impl crate::Resettable for BackupBusPmsMonitor0Spec {}
