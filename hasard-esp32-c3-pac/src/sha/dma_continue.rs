#[doc = "Register `DMA_CONTINUE` writer"]
pub type W = crate::W<DmaContinueSpec>;
#[doc = "Field `DMA_CONTINUE` writer - Continue dma-sha."]
pub type DmaContinueW<'a, REG> = crate::BitWriter<'a, REG>;
impl W {
    #[doc = "Bit 0 - Continue dma-sha."]
    #[inline(always)]
    pub fn dma_continue(&mut self) -> DmaContinueW<'_, DmaContinueSpec> {
        DmaContinueW::new(self, 0)
    }
}
#[doc = "DMA configuration register 2.\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_continue::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DmaContinueSpec;
impl crate::RegisterSpec for DmaContinueSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`dma_continue::W`](W) writer structure"]
impl crate::Writable for DmaContinueSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DMA_CONTINUE to value 0"]
impl crate::Resettable for DmaContinueSpec {}
