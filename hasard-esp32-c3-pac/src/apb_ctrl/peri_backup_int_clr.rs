#[doc = "Register `PERI_BACKUP_INT_CLR` writer"]
pub type W = crate::W<PeriBackupIntClrSpec>;
#[doc = "Field `PERI_BACKUP_DONE_INT_CLR` writer - reg_peri_backup_done_int_clr"]
pub type PeriBackupDoneIntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PERI_BACKUP_ERR_INT_CLR` writer - reg_peri_backup_err_int_clr"]
pub type PeriBackupErrIntClrW<'a, REG> = crate::BitWriter<'a, REG>;
impl W {
    #[doc = "Bit 0 - reg_peri_backup_done_int_clr"]
    #[inline(always)]
    pub fn peri_backup_done_int_clr(&mut self) -> PeriBackupDoneIntClrW<'_, PeriBackupIntClrSpec> {
        PeriBackupDoneIntClrW::new(self, 0)
    }
    #[doc = "Bit 1 - reg_peri_backup_err_int_clr"]
    #[inline(always)]
    pub fn peri_backup_err_int_clr(&mut self) -> PeriBackupErrIntClrW<'_, PeriBackupIntClrSpec> {
        PeriBackupErrIntClrW::new(self, 1)
    }
}
#[doc = "APB_CTRL_PERI_BACKUP_INT_CLR_REG\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`peri_backup_int_clr::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PeriBackupIntClrSpec;
impl crate::RegisterSpec for PeriBackupIntClrSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`peri_backup_int_clr::W`](W) writer structure"]
impl crate::Writable for PeriBackupIntClrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets PERI_BACKUP_INT_CLR to value 0"]
impl crate::Resettable for PeriBackupIntClrSpec {}
