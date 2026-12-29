#[doc = "Register `BACKUP_BUS_PMS_MONITOR_1` reader"]
pub type R = crate::R<BackupBusPmsMonitor1Spec>;
#[doc = "Register `BACKUP_BUS_PMS_MONITOR_1` writer"]
pub type W = crate::W<BackupBusPmsMonitor1Spec>;
#[doc = "Field `BACKUP_BUS_PMS_MONITOR_VIOLATE_CLR` reader - backup_bus_pms_monitor_violate_clr"]
pub type BackupBusPmsMonitorViolateClrR = crate::BitReader;
#[doc = "Field `BACKUP_BUS_PMS_MONITOR_VIOLATE_CLR` writer - backup_bus_pms_monitor_violate_clr"]
pub type BackupBusPmsMonitorViolateClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `BACKUP_BUS_PMS_MONITOR_VIOLATE_EN` reader - backup_bus_pms_monitor_violate_en"]
pub type BackupBusPmsMonitorViolateEnR = crate::BitReader;
#[doc = "Field `BACKUP_BUS_PMS_MONITOR_VIOLATE_EN` writer - backup_bus_pms_monitor_violate_en"]
pub type BackupBusPmsMonitorViolateEnW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - backup_bus_pms_monitor_violate_clr"]
    #[inline(always)]
    pub fn backup_bus_pms_monitor_violate_clr(&self) -> BackupBusPmsMonitorViolateClrR {
        BackupBusPmsMonitorViolateClrR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - backup_bus_pms_monitor_violate_en"]
    #[inline(always)]
    pub fn backup_bus_pms_monitor_violate_en(&self) -> BackupBusPmsMonitorViolateEnR {
        BackupBusPmsMonitorViolateEnR::new(((self.bits >> 1) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - backup_bus_pms_monitor_violate_clr"]
    #[inline(always)]
    pub fn backup_bus_pms_monitor_violate_clr(
        &mut self,
    ) -> BackupBusPmsMonitorViolateClrW<'_, BackupBusPmsMonitor1Spec> {
        BackupBusPmsMonitorViolateClrW::new(self, 0)
    }
    #[doc = "Bit 1 - backup_bus_pms_monitor_violate_en"]
    #[inline(always)]
    pub fn backup_bus_pms_monitor_violate_en(&mut self) -> BackupBusPmsMonitorViolateEnW<'_, BackupBusPmsMonitor1Spec> {
        BackupBusPmsMonitorViolateEnW::new(self, 1)
    }
}
#[doc = "SENSITIVE_BACKUP_BUS_PMS_MONITOR_1_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`backup_bus_pms_monitor_1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`backup_bus_pms_monitor_1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct BackupBusPmsMonitor1Spec;
impl crate::RegisterSpec for BackupBusPmsMonitor1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`backup_bus_pms_monitor_1::R`](R) reader structure"]
impl crate::Readable for BackupBusPmsMonitor1Spec {}
#[doc = "`write(|w| ..)` method takes [`backup_bus_pms_monitor_1::W`](W) writer structure"]
impl crate::Writable for BackupBusPmsMonitor1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets BACKUP_BUS_PMS_MONITOR_1 to value 0x03"]
impl crate::Resettable for BackupBusPmsMonitor1Spec {
    const RESET_VALUE: u32 = 0x03;
}
