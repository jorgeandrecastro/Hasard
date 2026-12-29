#[doc = "Register `PERI_BACKUP_MEM_ADDR` reader"]
pub type R = crate::R<PeriBackupMemAddrSpec>;
#[doc = "Register `PERI_BACKUP_MEM_ADDR` writer"]
pub type W = crate::W<PeriBackupMemAddrSpec>;
#[doc = "Field `BACKUP_MEM_START_ADDR` reader - reg_backup_mem_start_addr"]
pub type BackupMemStartAddrR = crate::FieldReader<u32>;
#[doc = "Field `BACKUP_MEM_START_ADDR` writer - reg_backup_mem_start_addr"]
pub type BackupMemStartAddrW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - reg_backup_mem_start_addr"]
    #[inline(always)]
    pub fn backup_mem_start_addr(&self) -> BackupMemStartAddrR {
        BackupMemStartAddrR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - reg_backup_mem_start_addr"]
    #[inline(always)]
    pub fn backup_mem_start_addr(&mut self) -> BackupMemStartAddrW<'_, PeriBackupMemAddrSpec> {
        BackupMemStartAddrW::new(self, 0)
    }
}
#[doc = "APB_CTRL_PERI_BACKUP_MEM_ADDR_REG_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`peri_backup_mem_addr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`peri_backup_mem_addr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PeriBackupMemAddrSpec;
impl crate::RegisterSpec for PeriBackupMemAddrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`peri_backup_mem_addr::R`](R) reader structure"]
impl crate::Readable for PeriBackupMemAddrSpec {}
#[doc = "`write(|w| ..)` method takes [`peri_backup_mem_addr::W`](W) writer structure"]
impl crate::Writable for PeriBackupMemAddrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets PERI_BACKUP_MEM_ADDR to value 0"]
impl crate::Resettable for PeriBackupMemAddrSpec {}
