#[doc = "Register `EXTERNAL_DEVICE_ENCRYPT_DECRYPT_CONTROL` reader"]
pub type R = crate::R<ExternalDeviceEncryptDecryptControlSpec>;
#[doc = "Register `EXTERNAL_DEVICE_ENCRYPT_DECRYPT_CONTROL` writer"]
pub type W = crate::W<ExternalDeviceEncryptDecryptControlSpec>;
#[doc = "Field `ENABLE_SPI_MANUAL_ENCRYPT` reader - reg_enable_spi_manual_encrypt"]
pub type EnableSpiManualEncryptR = crate::BitReader;
#[doc = "Field `ENABLE_SPI_MANUAL_ENCRYPT` writer - reg_enable_spi_manual_encrypt"]
pub type EnableSpiManualEncryptW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ENABLE_DOWNLOAD_DB_ENCRYPT` reader - reg_enable_download_db_encrypt"]
pub type EnableDownloadDbEncryptR = crate::BitReader;
#[doc = "Field `ENABLE_DOWNLOAD_DB_ENCRYPT` writer - reg_enable_download_db_encrypt"]
pub type EnableDownloadDbEncryptW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ENABLE_DOWNLOAD_G0CB_DECRYPT` reader - reg_enable_download_g0cb_decrypt"]
pub type EnableDownloadG0cbDecryptR = crate::BitReader;
#[doc = "Field `ENABLE_DOWNLOAD_G0CB_DECRYPT` writer - reg_enable_download_g0cb_decrypt"]
pub type EnableDownloadG0cbDecryptW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ENABLE_DOWNLOAD_MANUAL_ENCRYPT` reader - reg_enable_download_manual_encrypt"]
pub type EnableDownloadManualEncryptR = crate::BitReader;
#[doc = "Field `ENABLE_DOWNLOAD_MANUAL_ENCRYPT` writer - reg_enable_download_manual_encrypt"]
pub type EnableDownloadManualEncryptW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - reg_enable_spi_manual_encrypt"]
    #[inline(always)]
    pub fn enable_spi_manual_encrypt(&self) -> EnableSpiManualEncryptR {
        EnableSpiManualEncryptR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - reg_enable_download_db_encrypt"]
    #[inline(always)]
    pub fn enable_download_db_encrypt(&self) -> EnableDownloadDbEncryptR {
        EnableDownloadDbEncryptR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - reg_enable_download_g0cb_decrypt"]
    #[inline(always)]
    pub fn enable_download_g0cb_decrypt(&self) -> EnableDownloadG0cbDecryptR {
        EnableDownloadG0cbDecryptR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - reg_enable_download_manual_encrypt"]
    #[inline(always)]
    pub fn enable_download_manual_encrypt(&self) -> EnableDownloadManualEncryptR {
        EnableDownloadManualEncryptR::new(((self.bits >> 3) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - reg_enable_spi_manual_encrypt"]
    #[inline(always)]
    pub fn enable_spi_manual_encrypt(
        &mut self,
    ) -> EnableSpiManualEncryptW<'_, ExternalDeviceEncryptDecryptControlSpec> {
        EnableSpiManualEncryptW::new(self, 0)
    }
    #[doc = "Bit 1 - reg_enable_download_db_encrypt"]
    #[inline(always)]
    pub fn enable_download_db_encrypt(
        &mut self,
    ) -> EnableDownloadDbEncryptW<'_, ExternalDeviceEncryptDecryptControlSpec> {
        EnableDownloadDbEncryptW::new(self, 1)
    }
    #[doc = "Bit 2 - reg_enable_download_g0cb_decrypt"]
    #[inline(always)]
    pub fn enable_download_g0cb_decrypt(
        &mut self,
    ) -> EnableDownloadG0cbDecryptW<'_, ExternalDeviceEncryptDecryptControlSpec> {
        EnableDownloadG0cbDecryptW::new(self, 2)
    }
    #[doc = "Bit 3 - reg_enable_download_manual_encrypt"]
    #[inline(always)]
    pub fn enable_download_manual_encrypt(
        &mut self,
    ) -> EnableDownloadManualEncryptW<'_, ExternalDeviceEncryptDecryptControlSpec> {
        EnableDownloadManualEncryptW::new(self, 3)
    }
}
#[doc = "SYSTEM_EXTERNAL_DEVICE_ENCRYPT_DECRYPT_CONTROL_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`external_device_encrypt_decrypt_control::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`external_device_encrypt_decrypt_control::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ExternalDeviceEncryptDecryptControlSpec;
impl crate::RegisterSpec for ExternalDeviceEncryptDecryptControlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`external_device_encrypt_decrypt_control::R`](R) reader structure"]
impl crate::Readable for ExternalDeviceEncryptDecryptControlSpec {}
#[doc = "`write(|w| ..)` method takes [`external_device_encrypt_decrypt_control::W`](W) writer structure"]
impl crate::Writable for ExternalDeviceEncryptDecryptControlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets EXTERNAL_DEVICE_ENCRYPT_DECRYPT_CONTROL to value 0"]
impl crate::Resettable for ExternalDeviceEncryptDecryptControlSpec {}
