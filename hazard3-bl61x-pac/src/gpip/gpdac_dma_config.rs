#[doc = "Register `gpdac_dma_config` reader"]
pub type R = crate::R<GpdacDmaConfigSpec>;
#[doc = "Register `gpdac_dma_config` writer"]
pub type W = crate::W<GpdacDmaConfigSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "Digital-to-Analog Converter DMA configuration\n\nYou can [`read`](crate::Reg::read) this register and get [`gpdac_dma_config::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpdac_dma_config::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpdacDmaConfigSpec;
impl crate::RegisterSpec for GpdacDmaConfigSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpdac_dma_config::R`](R) reader structure"]
impl crate::Readable for GpdacDmaConfigSpec {}
#[doc = "`write(|w| ..)` method takes [`gpdac_dma_config::W`](W) writer structure"]
impl crate::Writable for GpdacDmaConfigSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpdac_dma_config to value 0"]
impl crate::Resettable for GpdacDmaConfigSpec {}
