#[doc = "Register `RD_REPEAT_ERR2` reader"]
pub type R = crate::R<RdRepeatErr2Spec>;
#[doc = "Field `KEY_PURPOSE_2_ERR` reader - If any bit in KEY_PURPOSE_2 is 1, then it indicates a programming error."]
pub type KeyPurpose2ErrR = crate::FieldReader;
#[doc = "Field `KEY_PURPOSE_3_ERR` reader - If any bit in KEY_PURPOSE_3 is 1, then it indicates a programming error."]
pub type KeyPurpose3ErrR = crate::FieldReader;
#[doc = "Field `KEY_PURPOSE_4_ERR` reader - If any bit in KEY_PURPOSE_4 is 1, then it indicates a programming error."]
pub type KeyPurpose4ErrR = crate::FieldReader;
#[doc = "Field `KEY_PURPOSE_5_ERR` reader - If any bit in KEY_PURPOSE_5 is 1, then it indicates a programming error."]
pub type KeyPurpose5ErrR = crate::FieldReader;
#[doc = "Field `RPT4_RESERVED3_ERR` reader - Reserved."]
pub type Rpt4Reserved3ErrR = crate::FieldReader;
#[doc = "Field `SECURE_BOOT_EN_ERR` reader - If SECURE_BOOT_EN is 1, then it indicates a programming error."]
pub type SecureBootEnErrR = crate::BitReader;
#[doc = "Field `SECURE_BOOT_AGGRESSIVE_REVOKE_ERR` reader - If SECURE_BOOT_AGGRESSIVE_REVOKE is 1, then it indicates a programming error."]
pub type SecureBootAggressiveRevokeErrR = crate::BitReader;
#[doc = "Field `RPT4_RESERVED0_ERR` reader - Reserved."]
pub type Rpt4Reserved0ErrR = crate::FieldReader;
#[doc = "Field `FLASH_TPUW_ERR` reader - If any bit in FLASH_TPUM is 1, then it indicates a programming error."]
pub type FlashTpuwErrR = crate::FieldReader;
impl R {
    #[doc = "Bits 0:3 - If any bit in KEY_PURPOSE_2 is 1, then it indicates a programming error."]
    #[inline(always)]
    pub fn key_purpose_2_err(&self) -> KeyPurpose2ErrR {
        KeyPurpose2ErrR::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:7 - If any bit in KEY_PURPOSE_3 is 1, then it indicates a programming error."]
    #[inline(always)]
    pub fn key_purpose_3_err(&self) -> KeyPurpose3ErrR {
        KeyPurpose3ErrR::new(((self.bits >> 4) & 0x0f) as u8)
    }
    #[doc = "Bits 8:11 - If any bit in KEY_PURPOSE_4 is 1, then it indicates a programming error."]
    #[inline(always)]
    pub fn key_purpose_4_err(&self) -> KeyPurpose4ErrR {
        KeyPurpose4ErrR::new(((self.bits >> 8) & 0x0f) as u8)
    }
    #[doc = "Bits 12:15 - If any bit in KEY_PURPOSE_5 is 1, then it indicates a programming error."]
    #[inline(always)]
    pub fn key_purpose_5_err(&self) -> KeyPurpose5ErrR {
        KeyPurpose5ErrR::new(((self.bits >> 12) & 0x0f) as u8)
    }
    #[doc = "Bits 16:19 - Reserved."]
    #[inline(always)]
    pub fn rpt4_reserved3_err(&self) -> Rpt4Reserved3ErrR {
        Rpt4Reserved3ErrR::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bit 20 - If SECURE_BOOT_EN is 1, then it indicates a programming error."]
    #[inline(always)]
    pub fn secure_boot_en_err(&self) -> SecureBootEnErrR {
        SecureBootEnErrR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - If SECURE_BOOT_AGGRESSIVE_REVOKE is 1, then it indicates a programming error."]
    #[inline(always)]
    pub fn secure_boot_aggressive_revoke_err(&self) -> SecureBootAggressiveRevokeErrR {
        SecureBootAggressiveRevokeErrR::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bits 22:27 - Reserved."]
    #[inline(always)]
    pub fn rpt4_reserved0_err(&self) -> Rpt4Reserved0ErrR {
        Rpt4Reserved0ErrR::new(((self.bits >> 22) & 0x3f) as u8)
    }
    #[doc = "Bits 28:31 - If any bit in FLASH_TPUM is 1, then it indicates a programming error."]
    #[inline(always)]
    pub fn flash_tpuw_err(&self) -> FlashTpuwErrR {
        FlashTpuwErrR::new(((self.bits >> 28) & 0x0f) as u8)
    }
}
#[doc = "Programming error record register 2 of BLOCK0.\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_repeat_err2::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RdRepeatErr2Spec;
impl crate::RegisterSpec for RdRepeatErr2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rd_repeat_err2::R`](R) reader structure"]
impl crate::Readable for RdRepeatErr2Spec {}
#[doc = "`reset()` method sets RD_REPEAT_ERR2 to value 0"]
impl crate::Resettable for RdRepeatErr2Spec {}
