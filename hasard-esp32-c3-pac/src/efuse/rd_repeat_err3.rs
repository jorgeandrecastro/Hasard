#[doc = "Register `RD_REPEAT_ERR3` reader"]
pub type R = crate::R<RdRepeatErr3Spec>;
#[doc = "Field `DIS_DOWNLOAD_MODE_ERR` reader - If DIS_DOWNLOAD_MODE is 1, then it indicates a programming error."]
pub type DisDownloadModeErrR = crate::BitReader;
#[doc = "Field `DIS_LEGACY_SPI_BOOT_ERR` reader - If DIS_LEGACY_SPI_BOOT is 1, then it indicates a programming error."]
pub type DisLegacySpiBootErrR = crate::BitReader;
#[doc = "Field `UART_PRINT_CHANNEL_ERR` reader - If UART_PRINT_CHANNEL is 1, then it indicates a programming error."]
pub type UartPrintChannelErrR = crate::BitReader;
#[doc = "Field `FLASH_ECC_MODE_ERR` reader - If FLASH_ECC_MODE is 1, then it indicates a programming error."]
pub type FlashEccModeErrR = crate::BitReader;
#[doc = "Field `DIS_USB_DOWNLOAD_MODE_ERR` reader - If DIS_USB_DOWNLOAD_MODE is 1, then it indicates a programming error."]
pub type DisUsbDownloadModeErrR = crate::BitReader;
#[doc = "Field `ENABLE_SECURITY_DOWNLOAD_ERR` reader - If ENABLE_SECURITY_DOWNLOAD is 1, then it indicates a programming error."]
pub type EnableSecurityDownloadErrR = crate::BitReader;
#[doc = "Field `UART_PRINT_CONTROL_ERR` reader - If any bit in UART_PRINT_CONTROL is 1, then it indicates a programming error."]
pub type UartPrintControlErrR = crate::FieldReader;
#[doc = "Field `PIN_POWER_SELECTION_ERR` reader - If PIN_POWER_SELECTION is 1, then it indicates a programming error."]
pub type PinPowerSelectionErrR = crate::BitReader;
#[doc = "Field `FLASH_TYPE_ERR` reader - If FLASH_TYPE is 1, then it indicates a programming error."]
pub type FlashTypeErrR = crate::BitReader;
#[doc = "Field `FLASH_PAGE_SIZE_ERR` reader - If any bits in FLASH_PAGE_SIZE is 1, then it indicates a programming error."]
pub type FlashPageSizeErrR = crate::FieldReader;
#[doc = "Field `FLASH_ECC_EN_ERR` reader - If FLASH_ECC_EN_ERR is 1, then it indicates a programming error."]
pub type FlashEccEnErrR = crate::BitReader;
#[doc = "Field `FORCE_SEND_RESUME_ERR` reader - If FORCE_SEND_RESUME is 1, then it indicates a programming error."]
pub type ForceSendResumeErrR = crate::BitReader;
#[doc = "Field `SECURE_VERSION_ERR` reader - If any bit in SECURE_VERSION is 1, then it indicates a programming error."]
pub type SecureVersionErrR = crate::FieldReader<u16>;
#[doc = "Field `RPT4_RESERVED1_ERR` reader - Reserved."]
pub type Rpt4Reserved1ErrR = crate::FieldReader;
impl R {
    #[doc = "Bit 0 - If DIS_DOWNLOAD_MODE is 1, then it indicates a programming error."]
    #[inline(always)]
    pub fn dis_download_mode_err(&self) -> DisDownloadModeErrR {
        DisDownloadModeErrR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - If DIS_LEGACY_SPI_BOOT is 1, then it indicates a programming error."]
    #[inline(always)]
    pub fn dis_legacy_spi_boot_err(&self) -> DisLegacySpiBootErrR {
        DisLegacySpiBootErrR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - If UART_PRINT_CHANNEL is 1, then it indicates a programming error."]
    #[inline(always)]
    pub fn uart_print_channel_err(&self) -> UartPrintChannelErrR {
        UartPrintChannelErrR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - If FLASH_ECC_MODE is 1, then it indicates a programming error."]
    #[inline(always)]
    pub fn flash_ecc_mode_err(&self) -> FlashEccModeErrR {
        FlashEccModeErrR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - If DIS_USB_DOWNLOAD_MODE is 1, then it indicates a programming error."]
    #[inline(always)]
    pub fn dis_usb_download_mode_err(&self) -> DisUsbDownloadModeErrR {
        DisUsbDownloadModeErrR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - If ENABLE_SECURITY_DOWNLOAD is 1, then it indicates a programming error."]
    #[inline(always)]
    pub fn enable_security_download_err(&self) -> EnableSecurityDownloadErrR {
        EnableSecurityDownloadErrR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bits 6:7 - If any bit in UART_PRINT_CONTROL is 1, then it indicates a programming error."]
    #[inline(always)]
    pub fn uart_print_control_err(&self) -> UartPrintControlErrR {
        UartPrintControlErrR::new(((self.bits >> 6) & 3) as u8)
    }
    #[doc = "Bit 8 - If PIN_POWER_SELECTION is 1, then it indicates a programming error."]
    #[inline(always)]
    pub fn pin_power_selection_err(&self) -> PinPowerSelectionErrR {
        PinPowerSelectionErrR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - If FLASH_TYPE is 1, then it indicates a programming error."]
    #[inline(always)]
    pub fn flash_type_err(&self) -> FlashTypeErrR {
        FlashTypeErrR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bits 10:11 - If any bits in FLASH_PAGE_SIZE is 1, then it indicates a programming error."]
    #[inline(always)]
    pub fn flash_page_size_err(&self) -> FlashPageSizeErrR {
        FlashPageSizeErrR::new(((self.bits >> 10) & 3) as u8)
    }
    #[doc = "Bit 12 - If FLASH_ECC_EN_ERR is 1, then it indicates a programming error."]
    #[inline(always)]
    pub fn flash_ecc_en_err(&self) -> FlashEccEnErrR {
        FlashEccEnErrR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - If FORCE_SEND_RESUME is 1, then it indicates a programming error."]
    #[inline(always)]
    pub fn force_send_resume_err(&self) -> ForceSendResumeErrR {
        ForceSendResumeErrR::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bits 14:29 - If any bit in SECURE_VERSION is 1, then it indicates a programming error."]
    #[inline(always)]
    pub fn secure_version_err(&self) -> SecureVersionErrR {
        SecureVersionErrR::new(((self.bits >> 14) & 0xffff) as u16)
    }
    #[doc = "Bits 30:31 - Reserved."]
    #[inline(always)]
    pub fn rpt4_reserved1_err(&self) -> Rpt4Reserved1ErrR {
        Rpt4Reserved1ErrR::new(((self.bits >> 30) & 3) as u8)
    }
}
#[doc = "Programming error record register 3 of BLOCK0.\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_repeat_err3::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RdRepeatErr3Spec;
impl crate::RegisterSpec for RdRepeatErr3Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rd_repeat_err3::R`](R) reader structure"]
impl crate::Readable for RdRepeatErr3Spec {}
#[doc = "`reset()` method sets RD_REPEAT_ERR3 to value 0"]
impl crate::Resettable for RdRepeatErr3Spec {}
