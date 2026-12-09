#[doc = "Register `gpadc_dma_read` reader"]
pub type R = crate::R<GpadcDmaReadSpec>;
#[doc = "Register `gpadc_dma_read` writer"]
pub type W = crate::W<GpadcDmaReadSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "DMA data output of Generic Analog-to-Digital Converter\n\nYou can [`read`](crate::Reg::read) this register and get [`gpadc_dma_read::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpadc_dma_read::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpadcDmaReadSpec;
impl crate::RegisterSpec for GpadcDmaReadSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpadc_dma_read::R`](R) reader structure"]
impl crate::Readable for GpadcDmaReadSpec {}
#[doc = "`write(|w| ..)` method takes [`gpadc_dma_read::W`](W) writer structure"]
impl crate::Writable for GpadcDmaReadSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpadc_dma_read to value 0"]
impl crate::Resettable for GpadcDmaReadSpec {}
