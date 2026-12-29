#[doc = "Register `DMA_START` writer"]
pub type W = crate::W<DmaStartSpec>;
#[doc = "Field `DMA_START` writer - Start dma-sha."]
pub type DmaStartW<'a, REG> = crate::BitWriter<'a, REG>;
impl W {
    #[doc = "Bit 0 - Start dma-sha."]
    #[inline(always)]
    pub fn dma_start(&mut self) -> DmaStartW<'_, DmaStartSpec> {
        DmaStartW::new(self, 0)
    }
}
#[doc = "DMA configuration register 1.\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_start::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DmaStartSpec;
impl crate::RegisterSpec for DmaStartSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`dma_start::W`](W) writer structure"]
impl crate::Writable for DmaStartSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DMA_START to value 0"]
impl crate::Resettable for DmaStartSpec {}
