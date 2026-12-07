#[doc = "Register `gpdac_dma_write` reader"]
pub type R = crate::R<GpdacDmaWriteSpec>;
#[doc = "Register `gpdac_dma_write` writer"]
pub type W = crate::W<GpdacDmaWriteSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "DMA data input of Generic Digital-to-Analog Converter\n\nYou can [`read`](crate::Reg::read) this register and get [`gpdac_dma_write::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpdac_dma_write::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpdacDmaWriteSpec;
impl crate::RegisterSpec for GpdacDmaWriteSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpdac_dma_write::R`](R) reader structure"]
impl crate::Readable for GpdacDmaWriteSpec {}
#[doc = "`write(|w| ..)` method takes [`gpdac_dma_write::W`](W) writer structure"]
impl crate::Writable for GpdacDmaWriteSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpdac_dma_write to value 0"]
impl crate::Resettable for GpdacDmaWriteSpec {}
