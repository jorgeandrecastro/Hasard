#[doc = "Register `CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_1` reader"]
pub type R = crate::R<CoreXIram0Dram0DmaSplitLineConstrain1Spec>;
#[doc = "Register `CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_1` writer"]
pub type W = crate::W<CoreXIram0Dram0DmaSplitLineConstrain1Spec>;
#[doc = "Field `CORE_X_IRAM0_DRAM0_DMA_SRAM_CATEGORY_0` reader - core_x_iram0_dram0_dma_sram_category_0"]
pub type CoreXIram0Dram0DmaSramCategory0R = crate::FieldReader;
#[doc = "Field `CORE_X_IRAM0_DRAM0_DMA_SRAM_CATEGORY_0` writer - core_x_iram0_dram0_dma_sram_category_0"]
pub type CoreXIram0Dram0DmaSramCategory0W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `CORE_X_IRAM0_DRAM0_DMA_SRAM_CATEGORY_1` reader - core_x_iram0_dram0_dma_sram_category_1"]
pub type CoreXIram0Dram0DmaSramCategory1R = crate::FieldReader;
#[doc = "Field `CORE_X_IRAM0_DRAM0_DMA_SRAM_CATEGORY_1` writer - core_x_iram0_dram0_dma_sram_category_1"]
pub type CoreXIram0Dram0DmaSramCategory1W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `CORE_X_IRAM0_DRAM0_DMA_SRAM_CATEGORY_2` reader - core_x_iram0_dram0_dma_sram_category_2"]
pub type CoreXIram0Dram0DmaSramCategory2R = crate::FieldReader;
#[doc = "Field `CORE_X_IRAM0_DRAM0_DMA_SRAM_CATEGORY_2` writer - core_x_iram0_dram0_dma_sram_category_2"]
pub type CoreXIram0Dram0DmaSramCategory2W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `CORE_X_IRAM0_DRAM0_DMA_SRAM_SPLITADDR` reader - core_x_iram0_dram0_dma_sram_splitaddr"]
pub type CoreXIram0Dram0DmaSramSplitaddrR = crate::FieldReader;
#[doc = "Field `CORE_X_IRAM0_DRAM0_DMA_SRAM_SPLITADDR` writer - core_x_iram0_dram0_dma_sram_splitaddr"]
pub type CoreXIram0Dram0DmaSramSplitaddrW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
impl R {
    #[doc = "Bits 0:1 - core_x_iram0_dram0_dma_sram_category_0"]
    #[inline(always)]
    pub fn core_x_iram0_dram0_dma_sram_category_0(&self) -> CoreXIram0Dram0DmaSramCategory0R {
        CoreXIram0Dram0DmaSramCategory0R::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 2:3 - core_x_iram0_dram0_dma_sram_category_1"]
    #[inline(always)]
    pub fn core_x_iram0_dram0_dma_sram_category_1(&self) -> CoreXIram0Dram0DmaSramCategory1R {
        CoreXIram0Dram0DmaSramCategory1R::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bits 4:5 - core_x_iram0_dram0_dma_sram_category_2"]
    #[inline(always)]
    pub fn core_x_iram0_dram0_dma_sram_category_2(&self) -> CoreXIram0Dram0DmaSramCategory2R {
        CoreXIram0Dram0DmaSramCategory2R::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bits 14:21 - core_x_iram0_dram0_dma_sram_splitaddr"]
    #[inline(always)]
    pub fn core_x_iram0_dram0_dma_sram_splitaddr(&self) -> CoreXIram0Dram0DmaSramSplitaddrR {
        CoreXIram0Dram0DmaSramSplitaddrR::new(((self.bits >> 14) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:1 - core_x_iram0_dram0_dma_sram_category_0"]
    #[inline(always)]
    pub fn core_x_iram0_dram0_dma_sram_category_0(
        &mut self,
    ) -> CoreXIram0Dram0DmaSramCategory0W<'_, CoreXIram0Dram0DmaSplitLineConstrain1Spec> {
        CoreXIram0Dram0DmaSramCategory0W::new(self, 0)
    }
    #[doc = "Bits 2:3 - core_x_iram0_dram0_dma_sram_category_1"]
    #[inline(always)]
    pub fn core_x_iram0_dram0_dma_sram_category_1(
        &mut self,
    ) -> CoreXIram0Dram0DmaSramCategory1W<'_, CoreXIram0Dram0DmaSplitLineConstrain1Spec> {
        CoreXIram0Dram0DmaSramCategory1W::new(self, 2)
    }
    #[doc = "Bits 4:5 - core_x_iram0_dram0_dma_sram_category_2"]
    #[inline(always)]
    pub fn core_x_iram0_dram0_dma_sram_category_2(
        &mut self,
    ) -> CoreXIram0Dram0DmaSramCategory2W<'_, CoreXIram0Dram0DmaSplitLineConstrain1Spec> {
        CoreXIram0Dram0DmaSramCategory2W::new(self, 4)
    }
    #[doc = "Bits 14:21 - core_x_iram0_dram0_dma_sram_splitaddr"]
    #[inline(always)]
    pub fn core_x_iram0_dram0_dma_sram_splitaddr(
        &mut self,
    ) -> CoreXIram0Dram0DmaSramSplitaddrW<'_, CoreXIram0Dram0DmaSplitLineConstrain1Spec> {
        CoreXIram0Dram0DmaSramSplitaddrW::new(self, 14)
    }
}
#[doc = "SENSITIVE_CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_1_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_x_iram0_dram0_dma_split_line_constrain_1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`core_x_iram0_dram0_dma_split_line_constrain_1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CoreXIram0Dram0DmaSplitLineConstrain1Spec;
impl crate::RegisterSpec for CoreXIram0Dram0DmaSplitLineConstrain1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`core_x_iram0_dram0_dma_split_line_constrain_1::R`](R) reader structure"]
impl crate::Readable for CoreXIram0Dram0DmaSplitLineConstrain1Spec {}
#[doc = "`write(|w| ..)` method takes [`core_x_iram0_dram0_dma_split_line_constrain_1::W`](W) writer structure"]
impl crate::Writable for CoreXIram0Dram0DmaSplitLineConstrain1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_1 to value 0"]
impl crate::Resettable for CoreXIram0Dram0DmaSplitLineConstrain1Spec {}
