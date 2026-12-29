#[doc = "Register `CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_4` reader"]
pub type R = crate::R<CoreXIram0Dram0DmaSplitLineConstrain4Spec>;
#[doc = "Register `CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_4` writer"]
pub type W = crate::W<CoreXIram0Dram0DmaSplitLineConstrain4Spec>;
#[doc = "Field `CORE_X_DRAM0_DMA_SRAM_LINE_0_CATEGORY_0` reader - core_x_dram0_dma_sram_line_0_category_0"]
pub type CoreXDram0DmaSramLine0Category0R = crate::FieldReader;
#[doc = "Field `CORE_X_DRAM0_DMA_SRAM_LINE_0_CATEGORY_0` writer - core_x_dram0_dma_sram_line_0_category_0"]
pub type CoreXDram0DmaSramLine0Category0W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `CORE_X_DRAM0_DMA_SRAM_LINE_0_CATEGORY_1` reader - core_x_dram0_dma_sram_line_0_category_1"]
pub type CoreXDram0DmaSramLine0Category1R = crate::FieldReader;
#[doc = "Field `CORE_X_DRAM0_DMA_SRAM_LINE_0_CATEGORY_1` writer - core_x_dram0_dma_sram_line_0_category_1"]
pub type CoreXDram0DmaSramLine0Category1W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `CORE_X_DRAM0_DMA_SRAM_LINE_0_CATEGORY_2` reader - core_x_dram0_dma_sram_line_0_category_2"]
pub type CoreXDram0DmaSramLine0Category2R = crate::FieldReader;
#[doc = "Field `CORE_X_DRAM0_DMA_SRAM_LINE_0_CATEGORY_2` writer - core_x_dram0_dma_sram_line_0_category_2"]
pub type CoreXDram0DmaSramLine0Category2W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `CORE_X_DRAM0_DMA_SRAM_LINE_0_SPLITADDR` reader - core_x_dram0_dma_sram_line_0_splitaddr"]
pub type CoreXDram0DmaSramLine0SplitaddrR = crate::FieldReader;
#[doc = "Field `CORE_X_DRAM0_DMA_SRAM_LINE_0_SPLITADDR` writer - core_x_dram0_dma_sram_line_0_splitaddr"]
pub type CoreXDram0DmaSramLine0SplitaddrW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
impl R {
    #[doc = "Bits 0:1 - core_x_dram0_dma_sram_line_0_category_0"]
    #[inline(always)]
    pub fn core_x_dram0_dma_sram_line_0_category_0(&self) -> CoreXDram0DmaSramLine0Category0R {
        CoreXDram0DmaSramLine0Category0R::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 2:3 - core_x_dram0_dma_sram_line_0_category_1"]
    #[inline(always)]
    pub fn core_x_dram0_dma_sram_line_0_category_1(&self) -> CoreXDram0DmaSramLine0Category1R {
        CoreXDram0DmaSramLine0Category1R::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bits 4:5 - core_x_dram0_dma_sram_line_0_category_2"]
    #[inline(always)]
    pub fn core_x_dram0_dma_sram_line_0_category_2(&self) -> CoreXDram0DmaSramLine0Category2R {
        CoreXDram0DmaSramLine0Category2R::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bits 14:21 - core_x_dram0_dma_sram_line_0_splitaddr"]
    #[inline(always)]
    pub fn core_x_dram0_dma_sram_line_0_splitaddr(&self) -> CoreXDram0DmaSramLine0SplitaddrR {
        CoreXDram0DmaSramLine0SplitaddrR::new(((self.bits >> 14) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:1 - core_x_dram0_dma_sram_line_0_category_0"]
    #[inline(always)]
    pub fn core_x_dram0_dma_sram_line_0_category_0(
        &mut self,
    ) -> CoreXDram0DmaSramLine0Category0W<'_, CoreXIram0Dram0DmaSplitLineConstrain4Spec> {
        CoreXDram0DmaSramLine0Category0W::new(self, 0)
    }
    #[doc = "Bits 2:3 - core_x_dram0_dma_sram_line_0_category_1"]
    #[inline(always)]
    pub fn core_x_dram0_dma_sram_line_0_category_1(
        &mut self,
    ) -> CoreXDram0DmaSramLine0Category1W<'_, CoreXIram0Dram0DmaSplitLineConstrain4Spec> {
        CoreXDram0DmaSramLine0Category1W::new(self, 2)
    }
    #[doc = "Bits 4:5 - core_x_dram0_dma_sram_line_0_category_2"]
    #[inline(always)]
    pub fn core_x_dram0_dma_sram_line_0_category_2(
        &mut self,
    ) -> CoreXDram0DmaSramLine0Category2W<'_, CoreXIram0Dram0DmaSplitLineConstrain4Spec> {
        CoreXDram0DmaSramLine0Category2W::new(self, 4)
    }
    #[doc = "Bits 14:21 - core_x_dram0_dma_sram_line_0_splitaddr"]
    #[inline(always)]
    pub fn core_x_dram0_dma_sram_line_0_splitaddr(
        &mut self,
    ) -> CoreXDram0DmaSramLine0SplitaddrW<'_, CoreXIram0Dram0DmaSplitLineConstrain4Spec> {
        CoreXDram0DmaSramLine0SplitaddrW::new(self, 14)
    }
}
#[doc = "SENSITIVE_CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_4_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_x_iram0_dram0_dma_split_line_constrain_4::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`core_x_iram0_dram0_dma_split_line_constrain_4::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CoreXIram0Dram0DmaSplitLineConstrain4Spec;
impl crate::RegisterSpec for CoreXIram0Dram0DmaSplitLineConstrain4Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`core_x_iram0_dram0_dma_split_line_constrain_4::R`](R) reader structure"]
impl crate::Readable for CoreXIram0Dram0DmaSplitLineConstrain4Spec {}
#[doc = "`write(|w| ..)` method takes [`core_x_iram0_dram0_dma_split_line_constrain_4::W`](W) writer structure"]
impl crate::Writable for CoreXIram0Dram0DmaSplitLineConstrain4Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_4 to value 0"]
impl crate::Resettable for CoreXIram0Dram0DmaSplitLineConstrain4Spec {}
