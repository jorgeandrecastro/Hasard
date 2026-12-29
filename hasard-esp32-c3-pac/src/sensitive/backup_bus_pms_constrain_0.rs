#[doc = "Register `BACKUP_BUS_PMS_CONSTRAIN_0` reader"]
pub type R = crate::R<BackupBusPmsConstrain0Spec>;
#[doc = "Register `BACKUP_BUS_PMS_CONSTRAIN_0` writer"]
pub type W = crate::W<BackupBusPmsConstrain0Spec>;
#[doc = "Field `BACKUP_BUS_PMS_CONSTRAIN_LOCK` reader - backup_bus_pms_constrain_lock"]
pub type BackupBusPmsConstrainLockR = crate::BitReader;
#[doc = "Field `BACKUP_BUS_PMS_CONSTRAIN_LOCK` writer - backup_bus_pms_constrain_lock"]
pub type BackupBusPmsConstrainLockW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - backup_bus_pms_constrain_lock"]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_lock(&self) -> BackupBusPmsConstrainLockR {
        BackupBusPmsConstrainLockR::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - backup_bus_pms_constrain_lock"]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_lock(&mut self) -> BackupBusPmsConstrainLockW<'_, BackupBusPmsConstrain0Spec> {
        BackupBusPmsConstrainLockW::new(self, 0)
    }
}
#[doc = "SENSITIVE_BACKUP_BUS_PMS_CONSTRAIN_0_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`backup_bus_pms_constrain_0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`backup_bus_pms_constrain_0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct BackupBusPmsConstrain0Spec;
impl crate::RegisterSpec for BackupBusPmsConstrain0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`backup_bus_pms_constrain_0::R`](R) reader structure"]
impl crate::Readable for BackupBusPmsConstrain0Spec {}
#[doc = "`write(|w| ..)` method takes [`backup_bus_pms_constrain_0::W`](W) writer structure"]
impl crate::Writable for BackupBusPmsConstrain0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets BACKUP_BUS_PMS_CONSTRAIN_0 to value 0"]
impl crate::Resettable for BackupBusPmsConstrain0Spec {}
