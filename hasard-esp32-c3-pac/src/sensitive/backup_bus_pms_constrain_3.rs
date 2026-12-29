#[doc = "Register `BACKUP_BUS_PMS_CONSTRAIN_3` reader"]
pub type R = crate::R<BackupBusPmsConstrain3Spec>;
#[doc = "Register `BACKUP_BUS_PMS_CONSTRAIN_3` writer"]
pub type W = crate::W<BackupBusPmsConstrain3Spec>;
#[doc = "Field `BACKUP_BUS_PMS_CONSTRAIN_SPI_2` reader - backup_bus_pms_constrain_spi_2"]
pub type BackupBusPmsConstrainSpi2R = crate::FieldReader;
#[doc = "Field `BACKUP_BUS_PMS_CONSTRAIN_SPI_2` writer - backup_bus_pms_constrain_spi_2"]
pub type BackupBusPmsConstrainSpi2W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `BACKUP_BUS_PMS_CONSTRAIN_APB_CTRL` reader - backup_bus_pms_constrain_apb_ctrl"]
pub type BackupBusPmsConstrainApbCtrlR = crate::FieldReader;
#[doc = "Field `BACKUP_BUS_PMS_CONSTRAIN_APB_CTRL` writer - backup_bus_pms_constrain_apb_ctrl"]
pub type BackupBusPmsConstrainApbCtrlW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `BACKUP_BUS_PMS_CONSTRAIN_CAN` reader - backup_bus_pms_constrain_can"]
pub type BackupBusPmsConstrainCanR = crate::FieldReader;
#[doc = "Field `BACKUP_BUS_PMS_CONSTRAIN_CAN` writer - backup_bus_pms_constrain_can"]
pub type BackupBusPmsConstrainCanW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `BACKUP_BUS_PMS_CONSTRAIN_I2S1` reader - backup_bus_pms_constrain_i2s1"]
pub type BackupBusPmsConstrainI2s1R = crate::FieldReader;
#[doc = "Field `BACKUP_BUS_PMS_CONSTRAIN_I2S1` writer - backup_bus_pms_constrain_i2s1"]
pub type BackupBusPmsConstrainI2s1W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `BACKUP_BUS_PMS_CONSTRAIN_RWBT` reader - backup_bus_pms_constrain_rwbt"]
pub type BackupBusPmsConstrainRwbtR = crate::FieldReader;
#[doc = "Field `BACKUP_BUS_PMS_CONSTRAIN_RWBT` writer - backup_bus_pms_constrain_rwbt"]
pub type BackupBusPmsConstrainRwbtW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `BACKUP_BUS_PMS_CONSTRAIN_WIFIMAC` reader - backup_bus_pms_constrain_wifimac"]
pub type BackupBusPmsConstrainWifimacR = crate::FieldReader;
#[doc = "Field `BACKUP_BUS_PMS_CONSTRAIN_WIFIMAC` writer - backup_bus_pms_constrain_wifimac"]
pub type BackupBusPmsConstrainWifimacW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `BACKUP_BUS_PMS_CONSTRAIN_PWR` reader - backup_bus_pms_constrain_pwr"]
pub type BackupBusPmsConstrainPwrR = crate::FieldReader;
#[doc = "Field `BACKUP_BUS_PMS_CONSTRAIN_PWR` writer - backup_bus_pms_constrain_pwr"]
pub type BackupBusPmsConstrainPwrW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bits 0:1 - backup_bus_pms_constrain_spi_2"]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_spi_2(&self) -> BackupBusPmsConstrainSpi2R {
        BackupBusPmsConstrainSpi2R::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 4:5 - backup_bus_pms_constrain_apb_ctrl"]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_apb_ctrl(&self) -> BackupBusPmsConstrainApbCtrlR {
        BackupBusPmsConstrainApbCtrlR::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bits 10:11 - backup_bus_pms_constrain_can"]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_can(&self) -> BackupBusPmsConstrainCanR {
        BackupBusPmsConstrainCanR::new(((self.bits >> 10) & 3) as u8)
    }
    #[doc = "Bits 14:15 - backup_bus_pms_constrain_i2s1"]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_i2s1(&self) -> BackupBusPmsConstrainI2s1R {
        BackupBusPmsConstrainI2s1R::new(((self.bits >> 14) & 3) as u8)
    }
    #[doc = "Bits 22:23 - backup_bus_pms_constrain_rwbt"]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_rwbt(&self) -> BackupBusPmsConstrainRwbtR {
        BackupBusPmsConstrainRwbtR::new(((self.bits >> 22) & 3) as u8)
    }
    #[doc = "Bits 26:27 - backup_bus_pms_constrain_wifimac"]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_wifimac(&self) -> BackupBusPmsConstrainWifimacR {
        BackupBusPmsConstrainWifimacR::new(((self.bits >> 26) & 3) as u8)
    }
    #[doc = "Bits 28:29 - backup_bus_pms_constrain_pwr"]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_pwr(&self) -> BackupBusPmsConstrainPwrR {
        BackupBusPmsConstrainPwrR::new(((self.bits >> 28) & 3) as u8)
    }
}
impl W {
    #[doc = "Bits 0:1 - backup_bus_pms_constrain_spi_2"]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_spi_2(&mut self) -> BackupBusPmsConstrainSpi2W<'_, BackupBusPmsConstrain3Spec> {
        BackupBusPmsConstrainSpi2W::new(self, 0)
    }
    #[doc = "Bits 4:5 - backup_bus_pms_constrain_apb_ctrl"]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_apb_ctrl(
        &mut self,
    ) -> BackupBusPmsConstrainApbCtrlW<'_, BackupBusPmsConstrain3Spec> {
        BackupBusPmsConstrainApbCtrlW::new(self, 4)
    }
    #[doc = "Bits 10:11 - backup_bus_pms_constrain_can"]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_can(&mut self) -> BackupBusPmsConstrainCanW<'_, BackupBusPmsConstrain3Spec> {
        BackupBusPmsConstrainCanW::new(self, 10)
    }
    #[doc = "Bits 14:15 - backup_bus_pms_constrain_i2s1"]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_i2s1(&mut self) -> BackupBusPmsConstrainI2s1W<'_, BackupBusPmsConstrain3Spec> {
        BackupBusPmsConstrainI2s1W::new(self, 14)
    }
    #[doc = "Bits 22:23 - backup_bus_pms_constrain_rwbt"]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_rwbt(&mut self) -> BackupBusPmsConstrainRwbtW<'_, BackupBusPmsConstrain3Spec> {
        BackupBusPmsConstrainRwbtW::new(self, 22)
    }
    #[doc = "Bits 26:27 - backup_bus_pms_constrain_wifimac"]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_wifimac(
        &mut self,
    ) -> BackupBusPmsConstrainWifimacW<'_, BackupBusPmsConstrain3Spec> {
        BackupBusPmsConstrainWifimacW::new(self, 26)
    }
    #[doc = "Bits 28:29 - backup_bus_pms_constrain_pwr"]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_pwr(&mut self) -> BackupBusPmsConstrainPwrW<'_, BackupBusPmsConstrain3Spec> {
        BackupBusPmsConstrainPwrW::new(self, 28)
    }
}
#[doc = "SENSITIVE_BACKUP_BUS_PMS_CONSTRAIN_3_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`backup_bus_pms_constrain_3::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`backup_bus_pms_constrain_3::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct BackupBusPmsConstrain3Spec;
impl crate::RegisterSpec for BackupBusPmsConstrain3Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`backup_bus_pms_constrain_3::R`](R) reader structure"]
impl crate::Readable for BackupBusPmsConstrain3Spec {}
#[doc = "`write(|w| ..)` method takes [`backup_bus_pms_constrain_3::W`](W) writer structure"]
impl crate::Writable for BackupBusPmsConstrain3Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets BACKUP_BUS_PMS_CONSTRAIN_3 to value 0x3cc0_cc33"]
impl crate::Resettable for BackupBusPmsConstrain3Spec {
    const RESET_VALUE: u32 = 0x3cc0_cc33;
}
