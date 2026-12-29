#[doc = "Register `DMA_APBPERI_LC_PMS_CONSTRAIN_1` reader"]
pub type R = crate::R<DmaApbperiLcPmsConstrain1Spec>;
#[doc = "Register `DMA_APBPERI_LC_PMS_CONSTRAIN_1` writer"]
pub type W = crate::W<DmaApbperiLcPmsConstrain1Spec>;
#[doc = "Field `DMA_APBPERI_LC_PMS_CONSTRAIN_SRAM_WORLD_0_PMS_0` reader - dma_apbperi_lc_pms_constrain_sram_world_0_pms_0"]
pub type DmaApbperiLcPmsConstrainSramWorld0Pms0R = crate::FieldReader;
#[doc = "Field `DMA_APBPERI_LC_PMS_CONSTRAIN_SRAM_WORLD_0_PMS_0` writer - dma_apbperi_lc_pms_constrain_sram_world_0_pms_0"]
pub type DmaApbperiLcPmsConstrainSramWorld0Pms0W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `DMA_APBPERI_LC_PMS_CONSTRAIN_SRAM_WORLD_0_PMS_1` reader - dma_apbperi_lc_pms_constrain_sram_world_0_pms_1"]
pub type DmaApbperiLcPmsConstrainSramWorld0Pms1R = crate::FieldReader;
#[doc = "Field `DMA_APBPERI_LC_PMS_CONSTRAIN_SRAM_WORLD_0_PMS_1` writer - dma_apbperi_lc_pms_constrain_sram_world_0_pms_1"]
pub type DmaApbperiLcPmsConstrainSramWorld0Pms1W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `DMA_APBPERI_LC_PMS_CONSTRAIN_SRAM_WORLD_0_PMS_2` reader - dma_apbperi_lc_pms_constrain_sram_world_0_pms_2"]
pub type DmaApbperiLcPmsConstrainSramWorld0Pms2R = crate::FieldReader;
#[doc = "Field `DMA_APBPERI_LC_PMS_CONSTRAIN_SRAM_WORLD_0_PMS_2` writer - dma_apbperi_lc_pms_constrain_sram_world_0_pms_2"]
pub type DmaApbperiLcPmsConstrainSramWorld0Pms2W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `DMA_APBPERI_LC_PMS_CONSTRAIN_SRAM_WORLD_0_PMS_3` reader - dma_apbperi_lc_pms_constrain_sram_world_0_pms_3"]
pub type DmaApbperiLcPmsConstrainSramWorld0Pms3R = crate::FieldReader;
#[doc = "Field `DMA_APBPERI_LC_PMS_CONSTRAIN_SRAM_WORLD_0_PMS_3` writer - dma_apbperi_lc_pms_constrain_sram_world_0_pms_3"]
pub type DmaApbperiLcPmsConstrainSramWorld0Pms3W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `DMA_APBPERI_LC_PMS_CONSTRAIN_SRAM_WORLD_1_PMS_0` reader - dma_apbperi_lc_pms_constrain_sram_world_1_pms_0"]
pub type DmaApbperiLcPmsConstrainSramWorld1Pms0R = crate::FieldReader;
#[doc = "Field `DMA_APBPERI_LC_PMS_CONSTRAIN_SRAM_WORLD_1_PMS_0` writer - dma_apbperi_lc_pms_constrain_sram_world_1_pms_0"]
pub type DmaApbperiLcPmsConstrainSramWorld1Pms0W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `DMA_APBPERI_LC_PMS_CONSTRAIN_SRAM_WORLD_1_PMS_1` reader - dma_apbperi_lc_pms_constrain_sram_world_1_pms_1"]
pub type DmaApbperiLcPmsConstrainSramWorld1Pms1R = crate::FieldReader;
#[doc = "Field `DMA_APBPERI_LC_PMS_CONSTRAIN_SRAM_WORLD_1_PMS_1` writer - dma_apbperi_lc_pms_constrain_sram_world_1_pms_1"]
pub type DmaApbperiLcPmsConstrainSramWorld1Pms1W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `DMA_APBPERI_LC_PMS_CONSTRAIN_SRAM_WORLD_1_PMS_2` reader - dma_apbperi_lc_pms_constrain_sram_world_1_pms_2"]
pub type DmaApbperiLcPmsConstrainSramWorld1Pms2R = crate::FieldReader;
#[doc = "Field `DMA_APBPERI_LC_PMS_CONSTRAIN_SRAM_WORLD_1_PMS_2` writer - dma_apbperi_lc_pms_constrain_sram_world_1_pms_2"]
pub type DmaApbperiLcPmsConstrainSramWorld1Pms2W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `DMA_APBPERI_LC_PMS_CONSTRAIN_SRAM_WORLD_1_PMS_3` reader - dma_apbperi_lc_pms_constrain_sram_world_1_pms_3"]
pub type DmaApbperiLcPmsConstrainSramWorld1Pms3R = crate::FieldReader;
#[doc = "Field `DMA_APBPERI_LC_PMS_CONSTRAIN_SRAM_WORLD_1_PMS_3` writer - dma_apbperi_lc_pms_constrain_sram_world_1_pms_3"]
pub type DmaApbperiLcPmsConstrainSramWorld1Pms3W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bits 0:1 - dma_apbperi_lc_pms_constrain_sram_world_0_pms_0"]
    #[inline(always)]
    pub fn dma_apbperi_lc_pms_constrain_sram_world_0_pms_0(&self) -> DmaApbperiLcPmsConstrainSramWorld0Pms0R {
        DmaApbperiLcPmsConstrainSramWorld0Pms0R::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 2:3 - dma_apbperi_lc_pms_constrain_sram_world_0_pms_1"]
    #[inline(always)]
    pub fn dma_apbperi_lc_pms_constrain_sram_world_0_pms_1(&self) -> DmaApbperiLcPmsConstrainSramWorld0Pms1R {
        DmaApbperiLcPmsConstrainSramWorld0Pms1R::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bits 4:5 - dma_apbperi_lc_pms_constrain_sram_world_0_pms_2"]
    #[inline(always)]
    pub fn dma_apbperi_lc_pms_constrain_sram_world_0_pms_2(&self) -> DmaApbperiLcPmsConstrainSramWorld0Pms2R {
        DmaApbperiLcPmsConstrainSramWorld0Pms2R::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bits 6:7 - dma_apbperi_lc_pms_constrain_sram_world_0_pms_3"]
    #[inline(always)]
    pub fn dma_apbperi_lc_pms_constrain_sram_world_0_pms_3(&self) -> DmaApbperiLcPmsConstrainSramWorld0Pms3R {
        DmaApbperiLcPmsConstrainSramWorld0Pms3R::new(((self.bits >> 6) & 3) as u8)
    }
    #[doc = "Bits 12:13 - dma_apbperi_lc_pms_constrain_sram_world_1_pms_0"]
    #[inline(always)]
    pub fn dma_apbperi_lc_pms_constrain_sram_world_1_pms_0(&self) -> DmaApbperiLcPmsConstrainSramWorld1Pms0R {
        DmaApbperiLcPmsConstrainSramWorld1Pms0R::new(((self.bits >> 12) & 3) as u8)
    }
    #[doc = "Bits 14:15 - dma_apbperi_lc_pms_constrain_sram_world_1_pms_1"]
    #[inline(always)]
    pub fn dma_apbperi_lc_pms_constrain_sram_world_1_pms_1(&self) -> DmaApbperiLcPmsConstrainSramWorld1Pms1R {
        DmaApbperiLcPmsConstrainSramWorld1Pms1R::new(((self.bits >> 14) & 3) as u8)
    }
    #[doc = "Bits 16:17 - dma_apbperi_lc_pms_constrain_sram_world_1_pms_2"]
    #[inline(always)]
    pub fn dma_apbperi_lc_pms_constrain_sram_world_1_pms_2(&self) -> DmaApbperiLcPmsConstrainSramWorld1Pms2R {
        DmaApbperiLcPmsConstrainSramWorld1Pms2R::new(((self.bits >> 16) & 3) as u8)
    }
    #[doc = "Bits 18:19 - dma_apbperi_lc_pms_constrain_sram_world_1_pms_3"]
    #[inline(always)]
    pub fn dma_apbperi_lc_pms_constrain_sram_world_1_pms_3(&self) -> DmaApbperiLcPmsConstrainSramWorld1Pms3R {
        DmaApbperiLcPmsConstrainSramWorld1Pms3R::new(((self.bits >> 18) & 3) as u8)
    }
}
impl W {
    #[doc = "Bits 0:1 - dma_apbperi_lc_pms_constrain_sram_world_0_pms_0"]
    #[inline(always)]
    pub fn dma_apbperi_lc_pms_constrain_sram_world_0_pms_0(
        &mut self,
    ) -> DmaApbperiLcPmsConstrainSramWorld0Pms0W<'_, DmaApbperiLcPmsConstrain1Spec> {
        DmaApbperiLcPmsConstrainSramWorld0Pms0W::new(self, 0)
    }
    #[doc = "Bits 2:3 - dma_apbperi_lc_pms_constrain_sram_world_0_pms_1"]
    #[inline(always)]
    pub fn dma_apbperi_lc_pms_constrain_sram_world_0_pms_1(
        &mut self,
    ) -> DmaApbperiLcPmsConstrainSramWorld0Pms1W<'_, DmaApbperiLcPmsConstrain1Spec> {
        DmaApbperiLcPmsConstrainSramWorld0Pms1W::new(self, 2)
    }
    #[doc = "Bits 4:5 - dma_apbperi_lc_pms_constrain_sram_world_0_pms_2"]
    #[inline(always)]
    pub fn dma_apbperi_lc_pms_constrain_sram_world_0_pms_2(
        &mut self,
    ) -> DmaApbperiLcPmsConstrainSramWorld0Pms2W<'_, DmaApbperiLcPmsConstrain1Spec> {
        DmaApbperiLcPmsConstrainSramWorld0Pms2W::new(self, 4)
    }
    #[doc = "Bits 6:7 - dma_apbperi_lc_pms_constrain_sram_world_0_pms_3"]
    #[inline(always)]
    pub fn dma_apbperi_lc_pms_constrain_sram_world_0_pms_3(
        &mut self,
    ) -> DmaApbperiLcPmsConstrainSramWorld0Pms3W<'_, DmaApbperiLcPmsConstrain1Spec> {
        DmaApbperiLcPmsConstrainSramWorld0Pms3W::new(self, 6)
    }
    #[doc = "Bits 12:13 - dma_apbperi_lc_pms_constrain_sram_world_1_pms_0"]
    #[inline(always)]
    pub fn dma_apbperi_lc_pms_constrain_sram_world_1_pms_0(
        &mut self,
    ) -> DmaApbperiLcPmsConstrainSramWorld1Pms0W<'_, DmaApbperiLcPmsConstrain1Spec> {
        DmaApbperiLcPmsConstrainSramWorld1Pms0W::new(self, 12)
    }
    #[doc = "Bits 14:15 - dma_apbperi_lc_pms_constrain_sram_world_1_pms_1"]
    #[inline(always)]
    pub fn dma_apbperi_lc_pms_constrain_sram_world_1_pms_1(
        &mut self,
    ) -> DmaApbperiLcPmsConstrainSramWorld1Pms1W<'_, DmaApbperiLcPmsConstrain1Spec> {
        DmaApbperiLcPmsConstrainSramWorld1Pms1W::new(self, 14)
    }
    #[doc = "Bits 16:17 - dma_apbperi_lc_pms_constrain_sram_world_1_pms_2"]
    #[inline(always)]
    pub fn dma_apbperi_lc_pms_constrain_sram_world_1_pms_2(
        &mut self,
    ) -> DmaApbperiLcPmsConstrainSramWorld1Pms2W<'_, DmaApbperiLcPmsConstrain1Spec> {
        DmaApbperiLcPmsConstrainSramWorld1Pms2W::new(self, 16)
    }
    #[doc = "Bits 18:19 - dma_apbperi_lc_pms_constrain_sram_world_1_pms_3"]
    #[inline(always)]
    pub fn dma_apbperi_lc_pms_constrain_sram_world_1_pms_3(
        &mut self,
    ) -> DmaApbperiLcPmsConstrainSramWorld1Pms3W<'_, DmaApbperiLcPmsConstrain1Spec> {
        DmaApbperiLcPmsConstrainSramWorld1Pms3W::new(self, 18)
    }
}
#[doc = "SENSITIVE_DMA_APBPERI_LC_PMS_CONSTRAIN_1_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_apbperi_lc_pms_constrain_1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_apbperi_lc_pms_constrain_1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DmaApbperiLcPmsConstrain1Spec;
impl crate::RegisterSpec for DmaApbperiLcPmsConstrain1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dma_apbperi_lc_pms_constrain_1::R`](R) reader structure"]
impl crate::Readable for DmaApbperiLcPmsConstrain1Spec {}
#[doc = "`write(|w| ..)` method takes [`dma_apbperi_lc_pms_constrain_1::W`](W) writer structure"]
impl crate::Writable for DmaApbperiLcPmsConstrain1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DMA_APBPERI_LC_PMS_CONSTRAIN_1 to value 0x000f_f0ff"]
impl crate::Resettable for DmaApbperiLcPmsConstrain1Spec {
    const RESET_VALUE: u32 = 0x000f_f0ff;
}
