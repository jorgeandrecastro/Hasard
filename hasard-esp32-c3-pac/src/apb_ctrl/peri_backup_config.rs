#[doc = "Register `PERI_BACKUP_CONFIG` reader"]
pub type R = crate::R<PeriBackupConfigSpec>;
#[doc = "Register `PERI_BACKUP_CONFIG` writer"]
pub type W = crate::W<PeriBackupConfigSpec>;
#[doc = "Field `PERI_BACKUP_FLOW_ERR` reader - reg_peri_backup_flow_err"]
pub type PeriBackupFlowErrR = crate::FieldReader;
#[doc = "Field `PERI_BACKUP_BURST_LIMIT` reader - reg_peri_backup_burst_limit"]
pub type PeriBackupBurstLimitR = crate::FieldReader;
#[doc = "Field `PERI_BACKUP_BURST_LIMIT` writer - reg_peri_backup_burst_limit"]
pub type PeriBackupBurstLimitW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `PERI_BACKUP_TOUT_THRES` reader - reg_peri_backup_tout_thres"]
pub type PeriBackupToutThresR = crate::FieldReader<u16>;
#[doc = "Field `PERI_BACKUP_TOUT_THRES` writer - reg_peri_backup_tout_thres"]
pub type PeriBackupToutThresW<'a, REG> = crate::FieldWriter<'a, REG, 10, u16>;
#[doc = "Field `PERI_BACKUP_SIZE` reader - reg_peri_backup_size"]
pub type PeriBackupSizeR = crate::FieldReader<u16>;
#[doc = "Field `PERI_BACKUP_SIZE` writer - reg_peri_backup_size"]
pub type PeriBackupSizeW<'a, REG> = crate::FieldWriter<'a, REG, 10, u16>;
#[doc = "Field `PERI_BACKUP_START` writer - reg_peri_backup_start"]
pub type PeriBackupStartW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PERI_BACKUP_TO_MEM` reader - reg_peri_backup_to_mem"]
pub type PeriBackupToMemR = crate::BitReader;
#[doc = "Field `PERI_BACKUP_TO_MEM` writer - reg_peri_backup_to_mem"]
pub type PeriBackupToMemW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PERI_BACKUP_ENA` reader - reg_peri_backup_ena"]
pub type PeriBackupEnaR = crate::BitReader;
#[doc = "Field `PERI_BACKUP_ENA` writer - reg_peri_backup_ena"]
pub type PeriBackupEnaW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 1:2 - reg_peri_backup_flow_err"]
    #[inline(always)]
    pub fn peri_backup_flow_err(&self) -> PeriBackupFlowErrR {
        PeriBackupFlowErrR::new(((self.bits >> 1) & 3) as u8)
    }
    #[doc = "Bits 4:8 - reg_peri_backup_burst_limit"]
    #[inline(always)]
    pub fn peri_backup_burst_limit(&self) -> PeriBackupBurstLimitR {
        PeriBackupBurstLimitR::new(((self.bits >> 4) & 0x1f) as u8)
    }
    #[doc = "Bits 9:18 - reg_peri_backup_tout_thres"]
    #[inline(always)]
    pub fn peri_backup_tout_thres(&self) -> PeriBackupToutThresR {
        PeriBackupToutThresR::new(((self.bits >> 9) & 0x03ff) as u16)
    }
    #[doc = "Bits 19:28 - reg_peri_backup_size"]
    #[inline(always)]
    pub fn peri_backup_size(&self) -> PeriBackupSizeR {
        PeriBackupSizeR::new(((self.bits >> 19) & 0x03ff) as u16)
    }
    #[doc = "Bit 30 - reg_peri_backup_to_mem"]
    #[inline(always)]
    pub fn peri_backup_to_mem(&self) -> PeriBackupToMemR {
        PeriBackupToMemR::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - reg_peri_backup_ena"]
    #[inline(always)]
    pub fn peri_backup_ena(&self) -> PeriBackupEnaR {
        PeriBackupEnaR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 4:8 - reg_peri_backup_burst_limit"]
    #[inline(always)]
    pub fn peri_backup_burst_limit(&mut self) -> PeriBackupBurstLimitW<'_, PeriBackupConfigSpec> {
        PeriBackupBurstLimitW::new(self, 4)
    }
    #[doc = "Bits 9:18 - reg_peri_backup_tout_thres"]
    #[inline(always)]
    pub fn peri_backup_tout_thres(&mut self) -> PeriBackupToutThresW<'_, PeriBackupConfigSpec> {
        PeriBackupToutThresW::new(self, 9)
    }
    #[doc = "Bits 19:28 - reg_peri_backup_size"]
    #[inline(always)]
    pub fn peri_backup_size(&mut self) -> PeriBackupSizeW<'_, PeriBackupConfigSpec> {
        PeriBackupSizeW::new(self, 19)
    }
    #[doc = "Bit 29 - reg_peri_backup_start"]
    #[inline(always)]
    pub fn peri_backup_start(&mut self) -> PeriBackupStartW<'_, PeriBackupConfigSpec> {
        PeriBackupStartW::new(self, 29)
    }
    #[doc = "Bit 30 - reg_peri_backup_to_mem"]
    #[inline(always)]
    pub fn peri_backup_to_mem(&mut self) -> PeriBackupToMemW<'_, PeriBackupConfigSpec> {
        PeriBackupToMemW::new(self, 30)
    }
    #[doc = "Bit 31 - reg_peri_backup_ena"]
    #[inline(always)]
    pub fn peri_backup_ena(&mut self) -> PeriBackupEnaW<'_, PeriBackupConfigSpec> {
        PeriBackupEnaW::new(self, 31)
    }
}
#[doc = "APB_CTRL_PERI_BACKUP_CONFIG_REG_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`peri_backup_config::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`peri_backup_config::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PeriBackupConfigSpec;
impl crate::RegisterSpec for PeriBackupConfigSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`peri_backup_config::R`](R) reader structure"]
impl crate::Readable for PeriBackupConfigSpec {}
#[doc = "`write(|w| ..)` method takes [`peri_backup_config::W`](W) writer structure"]
impl crate::Writable for PeriBackupConfigSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets PERI_BACKUP_CONFIG to value 0x6480"]
impl crate::Resettable for PeriBackupConfigSpec {
    const RESET_VALUE: u32 = 0x6480;
}
