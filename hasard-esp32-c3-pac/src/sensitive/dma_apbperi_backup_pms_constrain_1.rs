#[doc = "Register `DMA_APBPERI_BACKUP_PMS_CONSTRAIN_1` reader"]
pub type R = crate::R<DmaApbperiBackupPmsConstrain1Spec>;
#[doc = "Register `DMA_APBPERI_BACKUP_PMS_CONSTRAIN_1` writer"]
pub type W = crate::W<DmaApbperiBackupPmsConstrain1Spec>;
#[doc = "Field `DMA_APBPERI_BACKUP_PMS_CONSTRAIN_SRAM_WORLD_0_PMS_0` reader - dma_apbperi_backup_pms_constrain_sram_world_0_pms_0"]
pub type DmaApbperiBackupPmsConstrainSramWorld0Pms0R = crate::FieldReader;
#[doc = "Field `DMA_APBPERI_BACKUP_PMS_CONSTRAIN_SRAM_WORLD_0_PMS_0` writer - dma_apbperi_backup_pms_constrain_sram_world_0_pms_0"]
pub type DmaApbperiBackupPmsConstrainSramWorld0Pms0W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `DMA_APBPERI_BACKUP_PMS_CONSTRAIN_SRAM_WORLD_0_PMS_1` reader - dma_apbperi_backup_pms_constrain_sram_world_0_pms_1"]
pub type DmaApbperiBackupPmsConstrainSramWorld0Pms1R = crate::FieldReader;
#[doc = "Field `DMA_APBPERI_BACKUP_PMS_CONSTRAIN_SRAM_WORLD_0_PMS_1` writer - dma_apbperi_backup_pms_constrain_sram_world_0_pms_1"]
pub type DmaApbperiBackupPmsConstrainSramWorld0Pms1W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `DMA_APBPERI_BACKUP_PMS_CONSTRAIN_SRAM_WORLD_0_PMS_2` reader - dma_apbperi_backup_pms_constrain_sram_world_0_pms_2"]
pub type DmaApbperiBackupPmsConstrainSramWorld0Pms2R = crate::FieldReader;
#[doc = "Field `DMA_APBPERI_BACKUP_PMS_CONSTRAIN_SRAM_WORLD_0_PMS_2` writer - dma_apbperi_backup_pms_constrain_sram_world_0_pms_2"]
pub type DmaApbperiBackupPmsConstrainSramWorld0Pms2W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `DMA_APBPERI_BACKUP_PMS_CONSTRAIN_SRAM_WORLD_0_PMS_3` reader - dma_apbperi_backup_pms_constrain_sram_world_0_pms_3"]
pub type DmaApbperiBackupPmsConstrainSramWorld0Pms3R = crate::FieldReader;
#[doc = "Field `DMA_APBPERI_BACKUP_PMS_CONSTRAIN_SRAM_WORLD_0_PMS_3` writer - dma_apbperi_backup_pms_constrain_sram_world_0_pms_3"]
pub type DmaApbperiBackupPmsConstrainSramWorld0Pms3W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `DMA_APBPERI_BACKUP_PMS_CONSTRAIN_SRAM_WORLD_1_PMS_0` reader - dma_apbperi_backup_pms_constrain_sram_world_1_pms_0"]
pub type DmaApbperiBackupPmsConstrainSramWorld1Pms0R = crate::FieldReader;
#[doc = "Field `DMA_APBPERI_BACKUP_PMS_CONSTRAIN_SRAM_WORLD_1_PMS_0` writer - dma_apbperi_backup_pms_constrain_sram_world_1_pms_0"]
pub type DmaApbperiBackupPmsConstrainSramWorld1Pms0W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `DMA_APBPERI_BACKUP_PMS_CONSTRAIN_SRAM_WORLD_1_PMS_1` reader - dma_apbperi_backup_pms_constrain_sram_world_1_pms_1"]
pub type DmaApbperiBackupPmsConstrainSramWorld1Pms1R = crate::FieldReader;
#[doc = "Field `DMA_APBPERI_BACKUP_PMS_CONSTRAIN_SRAM_WORLD_1_PMS_1` writer - dma_apbperi_backup_pms_constrain_sram_world_1_pms_1"]
pub type DmaApbperiBackupPmsConstrainSramWorld1Pms1W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `DMA_APBPERI_BACKUP_PMS_CONSTRAIN_SRAM_WORLD_1_PMS_2` reader - dma_apbperi_backup_pms_constrain_sram_world_1_pms_2"]
pub type DmaApbperiBackupPmsConstrainSramWorld1Pms2R = crate::FieldReader;
#[doc = "Field `DMA_APBPERI_BACKUP_PMS_CONSTRAIN_SRAM_WORLD_1_PMS_2` writer - dma_apbperi_backup_pms_constrain_sram_world_1_pms_2"]
pub type DmaApbperiBackupPmsConstrainSramWorld1Pms2W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `DMA_APBPERI_BACKUP_PMS_CONSTRAIN_SRAM_WORLD_1_PMS_3` reader - dma_apbperi_backup_pms_constrain_sram_world_1_pms_3"]
pub type DmaApbperiBackupPmsConstrainSramWorld1Pms3R = crate::FieldReader;
#[doc = "Field `DMA_APBPERI_BACKUP_PMS_CONSTRAIN_SRAM_WORLD_1_PMS_3` writer - dma_apbperi_backup_pms_constrain_sram_world_1_pms_3"]
pub type DmaApbperiBackupPmsConstrainSramWorld1Pms3W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bits 0:1 - dma_apbperi_backup_pms_constrain_sram_world_0_pms_0"]
    #[inline(always)]
    pub fn dma_apbperi_backup_pms_constrain_sram_world_0_pms_0(&self) -> DmaApbperiBackupPmsConstrainSramWorld0Pms0R {
        DmaApbperiBackupPmsConstrainSramWorld0Pms0R::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 2:3 - dma_apbperi_backup_pms_constrain_sram_world_0_pms_1"]
    #[inline(always)]
    pub fn dma_apbperi_backup_pms_constrain_sram_world_0_pms_1(&self) -> DmaApbperiBackupPmsConstrainSramWorld0Pms1R {
        DmaApbperiBackupPmsConstrainSramWorld0Pms1R::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bits 4:5 - dma_apbperi_backup_pms_constrain_sram_world_0_pms_2"]
    #[inline(always)]
    pub fn dma_apbperi_backup_pms_constrain_sram_world_0_pms_2(&self) -> DmaApbperiBackupPmsConstrainSramWorld0Pms2R {
        DmaApbperiBackupPmsConstrainSramWorld0Pms2R::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bits 6:7 - dma_apbperi_backup_pms_constrain_sram_world_0_pms_3"]
    #[inline(always)]
    pub fn dma_apbperi_backup_pms_constrain_sram_world_0_pms_3(&self) -> DmaApbperiBackupPmsConstrainSramWorld0Pms3R {
        DmaApbperiBackupPmsConstrainSramWorld0Pms3R::new(((self.bits >> 6) & 3) as u8)
    }
    #[doc = "Bits 12:13 - dma_apbperi_backup_pms_constrain_sram_world_1_pms_0"]
    #[inline(always)]
    pub fn dma_apbperi_backup_pms_constrain_sram_world_1_pms_0(&self) -> DmaApbperiBackupPmsConstrainSramWorld1Pms0R {
        DmaApbperiBackupPmsConstrainSramWorld1Pms0R::new(((self.bits >> 12) & 3) as u8)
    }
    #[doc = "Bits 14:15 - dma_apbperi_backup_pms_constrain_sram_world_1_pms_1"]
    #[inline(always)]
    pub fn dma_apbperi_backup_pms_constrain_sram_world_1_pms_1(&self) -> DmaApbperiBackupPmsConstrainSramWorld1Pms1R {
        DmaApbperiBackupPmsConstrainSramWorld1Pms1R::new(((self.bits >> 14) & 3) as u8)
    }
    #[doc = "Bits 16:17 - dma_apbperi_backup_pms_constrain_sram_world_1_pms_2"]
    #[inline(always)]
    pub fn dma_apbperi_backup_pms_constrain_sram_world_1_pms_2(&self) -> DmaApbperiBackupPmsConstrainSramWorld1Pms2R {
        DmaApbperiBackupPmsConstrainSramWorld1Pms2R::new(((self.bits >> 16) & 3) as u8)
    }
    #[doc = "Bits 18:19 - dma_apbperi_backup_pms_constrain_sram_world_1_pms_3"]
    #[inline(always)]
    pub fn dma_apbperi_backup_pms_constrain_sram_world_1_pms_3(&self) -> DmaApbperiBackupPmsConstrainSramWorld1Pms3R {
        DmaApbperiBackupPmsConstrainSramWorld1Pms3R::new(((self.bits >> 18) & 3) as u8)
    }
}
impl W {
    #[doc = "Bits 0:1 - dma_apbperi_backup_pms_constrain_sram_world_0_pms_0"]
    #[inline(always)]
    pub fn dma_apbperi_backup_pms_constrain_sram_world_0_pms_0(
        &mut self,
    ) -> DmaApbperiBackupPmsConstrainSramWorld0Pms0W<'_, DmaApbperiBackupPmsConstrain1Spec> {
        DmaApbperiBackupPmsConstrainSramWorld0Pms0W::new(self, 0)
    }
    #[doc = "Bits 2:3 - dma_apbperi_backup_pms_constrain_sram_world_0_pms_1"]
    #[inline(always)]
    pub fn dma_apbperi_backup_pms_constrain_sram_world_0_pms_1(
        &mut self,
    ) -> DmaApbperiBackupPmsConstrainSramWorld0Pms1W<'_, DmaApbperiBackupPmsConstrain1Spec> {
        DmaApbperiBackupPmsConstrainSramWorld0Pms1W::new(self, 2)
    }
    #[doc = "Bits 4:5 - dma_apbperi_backup_pms_constrain_sram_world_0_pms_2"]
    #[inline(always)]
    pub fn dma_apbperi_backup_pms_constrain_sram_world_0_pms_2(
        &mut self,
    ) -> DmaApbperiBackupPmsConstrainSramWorld0Pms2W<'_, DmaApbperiBackupPmsConstrain1Spec> {
        DmaApbperiBackupPmsConstrainSramWorld0Pms2W::new(self, 4)
    }
    #[doc = "Bits 6:7 - dma_apbperi_backup_pms_constrain_sram_world_0_pms_3"]
    #[inline(always)]
    pub fn dma_apbperi_backup_pms_constrain_sram_world_0_pms_3(
        &mut self,
    ) -> DmaApbperiBackupPmsConstrainSramWorld0Pms3W<'_, DmaApbperiBackupPmsConstrain1Spec> {
        DmaApbperiBackupPmsConstrainSramWorld0Pms3W::new(self, 6)
    }
    #[doc = "Bits 12:13 - dma_apbperi_backup_pms_constrain_sram_world_1_pms_0"]
    #[inline(always)]
    pub fn dma_apbperi_backup_pms_constrain_sram_world_1_pms_0(
        &mut self,
    ) -> DmaApbperiBackupPmsConstrainSramWorld1Pms0W<'_, DmaApbperiBackupPmsConstrain1Spec> {
        DmaApbperiBackupPmsConstrainSramWorld1Pms0W::new(self, 12)
    }
    #[doc = "Bits 14:15 - dma_apbperi_backup_pms_constrain_sram_world_1_pms_1"]
    #[inline(always)]
    pub fn dma_apbperi_backup_pms_constrain_sram_world_1_pms_1(
        &mut self,
    ) -> DmaApbperiBackupPmsConstrainSramWorld1Pms1W<'_, DmaApbperiBackupPmsConstrain1Spec> {
        DmaApbperiBackupPmsConstrainSramWorld1Pms1W::new(self, 14)
    }
    #[doc = "Bits 16:17 - dma_apbperi_backup_pms_constrain_sram_world_1_pms_2"]
    #[inline(always)]
    pub fn dma_apbperi_backup_pms_constrain_sram_world_1_pms_2(
        &mut self,
    ) -> DmaApbperiBackupPmsConstrainSramWorld1Pms2W<'_, DmaApbperiBackupPmsConstrain1Spec> {
        DmaApbperiBackupPmsConstrainSramWorld1Pms2W::new(self, 16)
    }
    #[doc = "Bits 18:19 - dma_apbperi_backup_pms_constrain_sram_world_1_pms_3"]
    #[inline(always)]
    pub fn dma_apbperi_backup_pms_constrain_sram_world_1_pms_3(
        &mut self,
    ) -> DmaApbperiBackupPmsConstrainSramWorld1Pms3W<'_, DmaApbperiBackupPmsConstrain1Spec> {
        DmaApbperiBackupPmsConstrainSramWorld1Pms3W::new(self, 18)
    }
}
#[doc = "SENSITIVE_DMA_APBPERI_BACKUP_PMS_CONSTRAIN_1_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_apbperi_backup_pms_constrain_1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_apbperi_backup_pms_constrain_1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DmaApbperiBackupPmsConstrain1Spec;
impl crate::RegisterSpec for DmaApbperiBackupPmsConstrain1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dma_apbperi_backup_pms_constrain_1::R`](R) reader structure"]
impl crate::Readable for DmaApbperiBackupPmsConstrain1Spec {}
#[doc = "`write(|w| ..)` method takes [`dma_apbperi_backup_pms_constrain_1::W`](W) writer structure"]
impl crate::Writable for DmaApbperiBackupPmsConstrain1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DMA_APBPERI_BACKUP_PMS_CONSTRAIN_1 to value 0x000f_f0ff"]
impl crate::Resettable for DmaApbperiBackupPmsConstrain1Spec {
    const RESET_VALUE: u32 = 0x000f_f0ff;
}
