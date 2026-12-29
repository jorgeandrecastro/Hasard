#[doc = "Register `PERI_BACKUP_INT_ENA` reader"]
pub type R = crate::R<PeriBackupIntEnaSpec>;
#[doc = "Register `PERI_BACKUP_INT_ENA` writer"]
pub type W = crate::W<PeriBackupIntEnaSpec>;
#[doc = "Field `PERI_BACKUP_DONE_INT_ENA` reader - reg_peri_backup_done_int_ena"]
pub type PeriBackupDoneIntEnaR = crate::BitReader;
#[doc = "Field `PERI_BACKUP_DONE_INT_ENA` writer - reg_peri_backup_done_int_ena"]
pub type PeriBackupDoneIntEnaW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PERI_BACKUP_ERR_INT_ENA` reader - reg_peri_backup_err_int_ena"]
pub type PeriBackupErrIntEnaR = crate::BitReader;
#[doc = "Field `PERI_BACKUP_ERR_INT_ENA` writer - reg_peri_backup_err_int_ena"]
pub type PeriBackupErrIntEnaW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - reg_peri_backup_done_int_ena"]
    #[inline(always)]
    pub fn peri_backup_done_int_ena(&self) -> PeriBackupDoneIntEnaR {
        PeriBackupDoneIntEnaR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - reg_peri_backup_err_int_ena"]
    #[inline(always)]
    pub fn peri_backup_err_int_ena(&self) -> PeriBackupErrIntEnaR {
        PeriBackupErrIntEnaR::new(((self.bits >> 1) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - reg_peri_backup_done_int_ena"]
    #[inline(always)]
    pub fn peri_backup_done_int_ena(&mut self) -> PeriBackupDoneIntEnaW<'_, PeriBackupIntEnaSpec> {
        PeriBackupDoneIntEnaW::new(self, 0)
    }
    #[doc = "Bit 1 - reg_peri_backup_err_int_ena"]
    #[inline(always)]
    pub fn peri_backup_err_int_ena(&mut self) -> PeriBackupErrIntEnaW<'_, PeriBackupIntEnaSpec> {
        PeriBackupErrIntEnaW::new(self, 1)
    }
}
#[doc = "APB_CTRL_PERI_BACKUP_INT_ENA_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`peri_backup_int_ena::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`peri_backup_int_ena::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PeriBackupIntEnaSpec;
impl crate::RegisterSpec for PeriBackupIntEnaSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`peri_backup_int_ena::R`](R) reader structure"]
impl crate::Readable for PeriBackupIntEnaSpec {}
#[doc = "`write(|w| ..)` method takes [`peri_backup_int_ena::W`](W) writer structure"]
impl crate::Writable for PeriBackupIntEnaSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets PERI_BACKUP_INT_ENA to value 0"]
impl crate::Resettable for PeriBackupIntEnaSpec {}
