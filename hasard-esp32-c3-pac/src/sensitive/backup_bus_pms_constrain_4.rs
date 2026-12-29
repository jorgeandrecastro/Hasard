#[doc = "Register `BACKUP_BUS_PMS_CONSTRAIN_4` reader"]
pub type R = crate::R<BackupBusPmsConstrain4Spec>;
#[doc = "Register `BACKUP_BUS_PMS_CONSTRAIN_4` writer"]
pub type W = crate::W<BackupBusPmsConstrain4Spec>;
#[doc = "Field `BACKUP_BUS_PMS_CONSTRAIN_USB_WRAP` reader - backup_bus_pms_constrain_usb_wrap"]
pub type BackupBusPmsConstrainUsbWrapR = crate::FieldReader;
#[doc = "Field `BACKUP_BUS_PMS_CONSTRAIN_USB_WRAP` writer - backup_bus_pms_constrain_usb_wrap"]
pub type BackupBusPmsConstrainUsbWrapW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `BACKUP_BUS_PMS_CONSTRAIN_CRYPTO_PERI` reader - backup_bus_pms_constrain_crypto_peri"]
pub type BackupBusPmsConstrainCryptoPeriR = crate::FieldReader;
#[doc = "Field `BACKUP_BUS_PMS_CONSTRAIN_CRYPTO_PERI` writer - backup_bus_pms_constrain_crypto_peri"]
pub type BackupBusPmsConstrainCryptoPeriW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `BACKUP_BUS_PMS_CONSTRAIN_CRYPTO_DMA` reader - backup_bus_pms_constrain_crypto_dma"]
pub type BackupBusPmsConstrainCryptoDmaR = crate::FieldReader;
#[doc = "Field `BACKUP_BUS_PMS_CONSTRAIN_CRYPTO_DMA` writer - backup_bus_pms_constrain_crypto_dma"]
pub type BackupBusPmsConstrainCryptoDmaW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `BACKUP_BUS_PMS_CONSTRAIN_APB_ADC` reader - backup_bus_pms_constrain_apb_adc"]
pub type BackupBusPmsConstrainApbAdcR = crate::FieldReader;
#[doc = "Field `BACKUP_BUS_PMS_CONSTRAIN_APB_ADC` writer - backup_bus_pms_constrain_apb_adc"]
pub type BackupBusPmsConstrainApbAdcW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `BACKUP_BUS_PMS_CONSTRAIN_BT_PWR` reader - backup_bus_pms_constrain_bt_pwr"]
pub type BackupBusPmsConstrainBtPwrR = crate::FieldReader;
#[doc = "Field `BACKUP_BUS_PMS_CONSTRAIN_BT_PWR` writer - backup_bus_pms_constrain_bt_pwr"]
pub type BackupBusPmsConstrainBtPwrW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `BACKUP_BUS_PMS_CONSTRAIN_USB_DEVICE` reader - backup_bus_pms_constrain_usb_device"]
pub type BackupBusPmsConstrainUsbDeviceR = crate::FieldReader;
#[doc = "Field `BACKUP_BUS_PMS_CONSTRAIN_USB_DEVICE` writer - backup_bus_pms_constrain_usb_device"]
pub type BackupBusPmsConstrainUsbDeviceW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bits 2:3 - backup_bus_pms_constrain_usb_wrap"]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_usb_wrap(&self) -> BackupBusPmsConstrainUsbWrapR {
        BackupBusPmsConstrainUsbWrapR::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bits 4:5 - backup_bus_pms_constrain_crypto_peri"]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_crypto_peri(&self) -> BackupBusPmsConstrainCryptoPeriR {
        BackupBusPmsConstrainCryptoPeriR::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bits 6:7 - backup_bus_pms_constrain_crypto_dma"]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_crypto_dma(&self) -> BackupBusPmsConstrainCryptoDmaR {
        BackupBusPmsConstrainCryptoDmaR::new(((self.bits >> 6) & 3) as u8)
    }
    #[doc = "Bits 8:9 - backup_bus_pms_constrain_apb_adc"]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_apb_adc(&self) -> BackupBusPmsConstrainApbAdcR {
        BackupBusPmsConstrainApbAdcR::new(((self.bits >> 8) & 3) as u8)
    }
    #[doc = "Bits 12:13 - backup_bus_pms_constrain_bt_pwr"]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_bt_pwr(&self) -> BackupBusPmsConstrainBtPwrR {
        BackupBusPmsConstrainBtPwrR::new(((self.bits >> 12) & 3) as u8)
    }
    #[doc = "Bits 14:15 - backup_bus_pms_constrain_usb_device"]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_usb_device(&self) -> BackupBusPmsConstrainUsbDeviceR {
        BackupBusPmsConstrainUsbDeviceR::new(((self.bits >> 14) & 3) as u8)
    }
}
impl W {
    #[doc = "Bits 2:3 - backup_bus_pms_constrain_usb_wrap"]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_usb_wrap(
        &mut self,
    ) -> BackupBusPmsConstrainUsbWrapW<'_, BackupBusPmsConstrain4Spec> {
        BackupBusPmsConstrainUsbWrapW::new(self, 2)
    }
    #[doc = "Bits 4:5 - backup_bus_pms_constrain_crypto_peri"]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_crypto_peri(
        &mut self,
    ) -> BackupBusPmsConstrainCryptoPeriW<'_, BackupBusPmsConstrain4Spec> {
        BackupBusPmsConstrainCryptoPeriW::new(self, 4)
    }
    #[doc = "Bits 6:7 - backup_bus_pms_constrain_crypto_dma"]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_crypto_dma(
        &mut self,
    ) -> BackupBusPmsConstrainCryptoDmaW<'_, BackupBusPmsConstrain4Spec> {
        BackupBusPmsConstrainCryptoDmaW::new(self, 6)
    }
    #[doc = "Bits 8:9 - backup_bus_pms_constrain_apb_adc"]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_apb_adc(&mut self) -> BackupBusPmsConstrainApbAdcW<'_, BackupBusPmsConstrain4Spec> {
        BackupBusPmsConstrainApbAdcW::new(self, 8)
    }
    #[doc = "Bits 12:13 - backup_bus_pms_constrain_bt_pwr"]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_bt_pwr(&mut self) -> BackupBusPmsConstrainBtPwrW<'_, BackupBusPmsConstrain4Spec> {
        BackupBusPmsConstrainBtPwrW::new(self, 12)
    }
    #[doc = "Bits 14:15 - backup_bus_pms_constrain_usb_device"]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_usb_device(
        &mut self,
    ) -> BackupBusPmsConstrainUsbDeviceW<'_, BackupBusPmsConstrain4Spec> {
        BackupBusPmsConstrainUsbDeviceW::new(self, 14)
    }
}
#[doc = "SENSITIVE_BACKUP_BUS_PMS_CONSTRAIN_4_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`backup_bus_pms_constrain_4::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`backup_bus_pms_constrain_4::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct BackupBusPmsConstrain4Spec;
impl crate::RegisterSpec for BackupBusPmsConstrain4Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`backup_bus_pms_constrain_4::R`](R) reader structure"]
impl crate::Readable for BackupBusPmsConstrain4Spec {}
#[doc = "`write(|w| ..)` method takes [`backup_bus_pms_constrain_4::W`](W) writer structure"]
impl crate::Writable for BackupBusPmsConstrain4Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets BACKUP_BUS_PMS_CONSTRAIN_4 to value 0xf3fc"]
impl crate::Resettable for BackupBusPmsConstrain4Spec {
    const RESET_VALUE: u32 = 0xf3fc;
}
