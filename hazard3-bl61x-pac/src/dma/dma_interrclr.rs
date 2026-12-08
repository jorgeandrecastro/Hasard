#[doc = "Register `dma_interrclr` writer"]
pub type W = crate::W<DmaInterrclrSpec>;
#[doc = "Field `dma_interrclr` writer - "]
pub type DmaInterrclrW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
impl W {
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn dma_interrclr(&mut self) -> DmaInterrclrW<'_, DmaInterrclrSpec> {
        DmaInterrclrW::new(self, 0)
    }
}
#[doc = "dma_interrclr (from bouffalo_sdk lhal)\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_interrclr::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DmaInterrclrSpec;
impl crate::RegisterSpec for DmaInterrclrSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`dma_interrclr::W`](W) writer structure"]
impl crate::Writable for DmaInterrclrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets dma_interrclr to value 0"]
impl crate::Resettable for DmaInterrclrSpec {}
