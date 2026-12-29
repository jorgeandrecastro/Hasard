#[doc = "Register `PERI_BACKUP_INT_RAW` reader"]
pub type R = crate::R<PeriBackupIntRawSpec>;
#[doc = "Field `PERI_BACKUP_DONE_INT_RAW` reader - reg_peri_backup_done_int_raw"]
pub type PeriBackupDoneIntRawR = crate::BitReader;
#[doc = "Field `PERI_BACKUP_ERR_INT_RAW` reader - reg_peri_backup_err_int_raw"]
pub type PeriBackupErrIntRawR = crate::BitReader;
impl R {
    #[doc = "Bit 0 - reg_peri_backup_done_int_raw"]
    #[inline(always)]
    pub fn peri_backup_done_int_raw(&self) -> PeriBackupDoneIntRawR {
        PeriBackupDoneIntRawR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - reg_peri_backup_err_int_raw"]
    #[inline(always)]
    pub fn peri_backup_err_int_raw(&self) -> PeriBackupErrIntRawR {
        PeriBackupErrIntRawR::new(((self.bits >> 1) & 1) != 0)
    }
}
#[doc = "APB_CTRL_PERI_BACKUP_INT_RAW_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`peri_backup_int_raw::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PeriBackupIntRawSpec;
impl crate::RegisterSpec for PeriBackupIntRawSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`peri_backup_int_raw::R`](R) reader structure"]
impl crate::Readable for PeriBackupIntRawSpec {}
#[doc = "`reset()` method sets PERI_BACKUP_INT_RAW to value 0"]
impl crate::Resettable for PeriBackupIntRawSpec {}
