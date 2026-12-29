#[doc = "Register `CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_0` reader"]
pub type R = crate::R<CoreXIram0Dram0DmaSplitLineConstrain0Spec>;
#[doc = "Register `CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_0` writer"]
pub type W = crate::W<CoreXIram0Dram0DmaSplitLineConstrain0Spec>;
#[doc = "Field `CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_LOCK` reader - core_x_iram0_dram0_dma_split_line_constrain_lock"]
pub type CoreXIram0Dram0DmaSplitLineConstrainLockR = crate::BitReader;
#[doc = "Field `CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_LOCK` writer - core_x_iram0_dram0_dma_split_line_constrain_lock"]
pub type CoreXIram0Dram0DmaSplitLineConstrainLockW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - core_x_iram0_dram0_dma_split_line_constrain_lock"]
    #[inline(always)]
    pub fn core_x_iram0_dram0_dma_split_line_constrain_lock(&self) -> CoreXIram0Dram0DmaSplitLineConstrainLockR {
        CoreXIram0Dram0DmaSplitLineConstrainLockR::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - core_x_iram0_dram0_dma_split_line_constrain_lock"]
    #[inline(always)]
    pub fn core_x_iram0_dram0_dma_split_line_constrain_lock(
        &mut self,
    ) -> CoreXIram0Dram0DmaSplitLineConstrainLockW<'_, CoreXIram0Dram0DmaSplitLineConstrain0Spec> {
        CoreXIram0Dram0DmaSplitLineConstrainLockW::new(self, 0)
    }
}
#[doc = "SENSITIVE_CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_0_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_x_iram0_dram0_dma_split_line_constrain_0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`core_x_iram0_dram0_dma_split_line_constrain_0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CoreXIram0Dram0DmaSplitLineConstrain0Spec;
impl crate::RegisterSpec for CoreXIram0Dram0DmaSplitLineConstrain0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`core_x_iram0_dram0_dma_split_line_constrain_0::R`](R) reader structure"]
impl crate::Readable for CoreXIram0Dram0DmaSplitLineConstrain0Spec {}
#[doc = "`write(|w| ..)` method takes [`core_x_iram0_dram0_dma_split_line_constrain_0::W`](W) writer structure"]
impl crate::Writable for CoreXIram0Dram0DmaSplitLineConstrain0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_0 to value 0"]
impl crate::Resettable for CoreXIram0Dram0DmaSplitLineConstrain0Spec {}
