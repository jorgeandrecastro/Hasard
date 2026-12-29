#[doc = "Register `PERI_BACKUP_INT_ST` reader"]
pub type R = crate::R<PeriBackupIntStSpec>;
#[doc = "Field `PERI_BACKUP_DONE_INT_ST` reader - reg_peri_backup_done_int_st"]
pub type PeriBackupDoneIntStR = crate::BitReader;
#[doc = "Field `PERI_BACKUP_ERR_INT_ST` reader - reg_peri_backup_err_int_st"]
pub type PeriBackupErrIntStR = crate::BitReader;
impl R {
    #[doc = "Bit 0 - reg_peri_backup_done_int_st"]
    #[inline(always)]
    pub fn peri_backup_done_int_st(&self) -> PeriBackupDoneIntStR {
        PeriBackupDoneIntStR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - reg_peri_backup_err_int_st"]
    #[inline(always)]
    pub fn peri_backup_err_int_st(&self) -> PeriBackupErrIntStR {
        PeriBackupErrIntStR::new(((self.bits >> 1) & 1) != 0)
    }
}
#[doc = "APB_CTRL_PERI_BACKUP_INT_ST_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`peri_backup_int_st::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PeriBackupIntStSpec;
impl crate::RegisterSpec for PeriBackupIntStSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`peri_backup_int_st::R`](R) reader structure"]
impl crate::Readable for PeriBackupIntStSpec {}
#[doc = "`reset()` method sets PERI_BACKUP_INT_ST to value 0"]
impl crate::Resettable for PeriBackupIntStSpec {}
