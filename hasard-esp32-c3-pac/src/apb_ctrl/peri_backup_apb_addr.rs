#[doc = "Register `PERI_BACKUP_APB_ADDR` reader"]
pub type R = crate::R<PeriBackupApbAddrSpec>;
#[doc = "Register `PERI_BACKUP_APB_ADDR` writer"]
pub type W = crate::W<PeriBackupApbAddrSpec>;
#[doc = "Field `BACKUP_APB_START_ADDR` reader - reg_backup_apb_start_addr"]
pub type BackupApbStartAddrR = crate::FieldReader<u32>;
#[doc = "Field `BACKUP_APB_START_ADDR` writer - reg_backup_apb_start_addr"]
pub type BackupApbStartAddrW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - reg_backup_apb_start_addr"]
    #[inline(always)]
    pub fn backup_apb_start_addr(&self) -> BackupApbStartAddrR {
        BackupApbStartAddrR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - reg_backup_apb_start_addr"]
    #[inline(always)]
    pub fn backup_apb_start_addr(&mut self) -> BackupApbStartAddrW<'_, PeriBackupApbAddrSpec> {
        BackupApbStartAddrW::new(self, 0)
    }
}
#[doc = "APB_CTRL_PERI_BACKUP_APB_ADDR_REG_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`peri_backup_apb_addr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`peri_backup_apb_addr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PeriBackupApbAddrSpec;
impl crate::RegisterSpec for PeriBackupApbAddrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`peri_backup_apb_addr::R`](R) reader structure"]
impl crate::Readable for PeriBackupApbAddrSpec {}
#[doc = "`write(|w| ..)` method takes [`peri_backup_apb_addr::W`](W) writer structure"]
impl crate::Writable for PeriBackupApbAddrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets PERI_BACKUP_APB_ADDR to value 0"]
impl crate::Resettable for PeriBackupApbAddrSpec {}
