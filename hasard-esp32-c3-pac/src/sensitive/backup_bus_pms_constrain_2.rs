#[doc = "Register `BACKUP_BUS_PMS_CONSTRAIN_2` reader"]
pub type R = crate::R<BackupBusPmsConstrain2Spec>;
#[doc = "Register `BACKUP_BUS_PMS_CONSTRAIN_2` writer"]
pub type W = crate::W<BackupBusPmsConstrain2Spec>;
#[doc = "Field `BACKUP_BUS_PMS_CONSTRAIN_BT` reader - backup_bus_pms_constrain_bt"]
pub type BackupBusPmsConstrainBtR = crate::FieldReader;
#[doc = "Field `BACKUP_BUS_PMS_CONSTRAIN_BT` writer - backup_bus_pms_constrain_bt"]
pub type BackupBusPmsConstrainBtW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `BACKUP_BUS_PMS_CONSTRAIN_I2C_EXT0` reader - backup_bus_pms_constrain_i2c_ext0"]
pub type BackupBusPmsConstrainI2cExt0R = crate::FieldReader;
#[doc = "Field `BACKUP_BUS_PMS_CONSTRAIN_I2C_EXT0` writer - backup_bus_pms_constrain_i2c_ext0"]
pub type BackupBusPmsConstrainI2cExt0W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `BACKUP_BUS_PMS_CONSTRAIN_UHCI0` reader - backup_bus_pms_constrain_uhci0"]
pub type BackupBusPmsConstrainUhci0R = crate::FieldReader;
#[doc = "Field `BACKUP_BUS_PMS_CONSTRAIN_UHCI0` writer - backup_bus_pms_constrain_uhci0"]
pub type BackupBusPmsConstrainUhci0W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `BACKUP_BUS_PMS_CONSTRAIN_RMT` reader - backup_bus_pms_constrain_rmt"]
pub type BackupBusPmsConstrainRmtR = crate::FieldReader;
#[doc = "Field `BACKUP_BUS_PMS_CONSTRAIN_RMT` writer - backup_bus_pms_constrain_rmt"]
pub type BackupBusPmsConstrainRmtW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `BACKUP_BUS_PMS_CONSTRAIN_LEDC` reader - backup_bus_pms_constrain_ledc"]
pub type BackupBusPmsConstrainLedcR = crate::FieldReader;
#[doc = "Field `BACKUP_BUS_PMS_CONSTRAIN_LEDC` writer - backup_bus_pms_constrain_ledc"]
pub type BackupBusPmsConstrainLedcW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `BACKUP_BUS_PMS_CONSTRAIN_BB` reader - backup_bus_pms_constrain_bb"]
pub type BackupBusPmsConstrainBbR = crate::FieldReader;
#[doc = "Field `BACKUP_BUS_PMS_CONSTRAIN_BB` writer - backup_bus_pms_constrain_bb"]
pub type BackupBusPmsConstrainBbW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `BACKUP_BUS_PMS_CONSTRAIN_TIMERGROUP` reader - backup_bus_pms_constrain_timergroup"]
pub type BackupBusPmsConstrainTimergroupR = crate::FieldReader;
#[doc = "Field `BACKUP_BUS_PMS_CONSTRAIN_TIMERGROUP` writer - backup_bus_pms_constrain_timergroup"]
pub type BackupBusPmsConstrainTimergroupW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `BACKUP_BUS_PMS_CONSTRAIN_TIMERGROUP1` reader - backup_bus_pms_constrain_timergroup1"]
pub type BackupBusPmsConstrainTimergroup1R = crate::FieldReader;
#[doc = "Field `BACKUP_BUS_PMS_CONSTRAIN_TIMERGROUP1` writer - backup_bus_pms_constrain_timergroup1"]
pub type BackupBusPmsConstrainTimergroup1W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `BACKUP_BUS_PMS_CONSTRAIN_SYSTIMER` reader - backup_bus_pms_constrain_systimer"]
pub type BackupBusPmsConstrainSystimerR = crate::FieldReader;
#[doc = "Field `BACKUP_BUS_PMS_CONSTRAIN_SYSTIMER` writer - backup_bus_pms_constrain_systimer"]
pub type BackupBusPmsConstrainSystimerW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bits 0:1 - backup_bus_pms_constrain_bt"]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_bt(&self) -> BackupBusPmsConstrainBtR {
        BackupBusPmsConstrainBtR::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 4:5 - backup_bus_pms_constrain_i2c_ext0"]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_i2c_ext0(&self) -> BackupBusPmsConstrainI2cExt0R {
        BackupBusPmsConstrainI2cExt0R::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bits 6:7 - backup_bus_pms_constrain_uhci0"]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_uhci0(&self) -> BackupBusPmsConstrainUhci0R {
        BackupBusPmsConstrainUhci0R::new(((self.bits >> 6) & 3) as u8)
    }
    #[doc = "Bits 10:11 - backup_bus_pms_constrain_rmt"]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_rmt(&self) -> BackupBusPmsConstrainRmtR {
        BackupBusPmsConstrainRmtR::new(((self.bits >> 10) & 3) as u8)
    }
    #[doc = "Bits 16:17 - backup_bus_pms_constrain_ledc"]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_ledc(&self) -> BackupBusPmsConstrainLedcR {
        BackupBusPmsConstrainLedcR::new(((self.bits >> 16) & 3) as u8)
    }
    #[doc = "Bits 22:23 - backup_bus_pms_constrain_bb"]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_bb(&self) -> BackupBusPmsConstrainBbR {
        BackupBusPmsConstrainBbR::new(((self.bits >> 22) & 3) as u8)
    }
    #[doc = "Bits 26:27 - backup_bus_pms_constrain_timergroup"]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_timergroup(&self) -> BackupBusPmsConstrainTimergroupR {
        BackupBusPmsConstrainTimergroupR::new(((self.bits >> 26) & 3) as u8)
    }
    #[doc = "Bits 28:29 - backup_bus_pms_constrain_timergroup1"]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_timergroup1(&self) -> BackupBusPmsConstrainTimergroup1R {
        BackupBusPmsConstrainTimergroup1R::new(((self.bits >> 28) & 3) as u8)
    }
    #[doc = "Bits 30:31 - backup_bus_pms_constrain_systimer"]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_systimer(&self) -> BackupBusPmsConstrainSystimerR {
        BackupBusPmsConstrainSystimerR::new(((self.bits >> 30) & 3) as u8)
    }
}
impl W {
    #[doc = "Bits 0:1 - backup_bus_pms_constrain_bt"]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_bt(&mut self) -> BackupBusPmsConstrainBtW<'_, BackupBusPmsConstrain2Spec> {
        BackupBusPmsConstrainBtW::new(self, 0)
    }
    #[doc = "Bits 4:5 - backup_bus_pms_constrain_i2c_ext0"]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_i2c_ext0(
        &mut self,
    ) -> BackupBusPmsConstrainI2cExt0W<'_, BackupBusPmsConstrain2Spec> {
        BackupBusPmsConstrainI2cExt0W::new(self, 4)
    }
    #[doc = "Bits 6:7 - backup_bus_pms_constrain_uhci0"]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_uhci0(&mut self) -> BackupBusPmsConstrainUhci0W<'_, BackupBusPmsConstrain2Spec> {
        BackupBusPmsConstrainUhci0W::new(self, 6)
    }
    #[doc = "Bits 10:11 - backup_bus_pms_constrain_rmt"]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_rmt(&mut self) -> BackupBusPmsConstrainRmtW<'_, BackupBusPmsConstrain2Spec> {
        BackupBusPmsConstrainRmtW::new(self, 10)
    }
    #[doc = "Bits 16:17 - backup_bus_pms_constrain_ledc"]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_ledc(&mut self) -> BackupBusPmsConstrainLedcW<'_, BackupBusPmsConstrain2Spec> {
        BackupBusPmsConstrainLedcW::new(self, 16)
    }
    #[doc = "Bits 22:23 - backup_bus_pms_constrain_bb"]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_bb(&mut self) -> BackupBusPmsConstrainBbW<'_, BackupBusPmsConstrain2Spec> {
        BackupBusPmsConstrainBbW::new(self, 22)
    }
    #[doc = "Bits 26:27 - backup_bus_pms_constrain_timergroup"]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_timergroup(
        &mut self,
    ) -> BackupBusPmsConstrainTimergroupW<'_, BackupBusPmsConstrain2Spec> {
        BackupBusPmsConstrainTimergroupW::new(self, 26)
    }
    #[doc = "Bits 28:29 - backup_bus_pms_constrain_timergroup1"]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_timergroup1(
        &mut self,
    ) -> BackupBusPmsConstrainTimergroup1W<'_, BackupBusPmsConstrain2Spec> {
        BackupBusPmsConstrainTimergroup1W::new(self, 28)
    }
    #[doc = "Bits 30:31 - backup_bus_pms_constrain_systimer"]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_systimer(
        &mut self,
    ) -> BackupBusPmsConstrainSystimerW<'_, BackupBusPmsConstrain2Spec> {
        BackupBusPmsConstrainSystimerW::new(self, 30)
    }
}
#[doc = "SENSITIVE_BACKUP_BUS_PMS_CONSTRAIN_2_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`backup_bus_pms_constrain_2::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`backup_bus_pms_constrain_2::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct BackupBusPmsConstrain2Spec;
impl crate::RegisterSpec for BackupBusPmsConstrain2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`backup_bus_pms_constrain_2::R`](R) reader structure"]
impl crate::Readable for BackupBusPmsConstrain2Spec {}
#[doc = "`write(|w| ..)` method takes [`backup_bus_pms_constrain_2::W`](W) writer structure"]
impl crate::Writable for BackupBusPmsConstrain2Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets BACKUP_BUS_PMS_CONSTRAIN_2 to value 0xfcc3_0cf3"]
impl crate::Resettable for BackupBusPmsConstrain2Spec {
    const RESET_VALUE: u32 = 0xfcc3_0cf3;
}
