#[doc = "Register `dma_inttcclear` writer"]
pub type W = crate::W<DmaInttcclearSpec>;
#[doc = "Field `dma_inttcclear` writer - "]
pub type DmaInttcclearW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
impl W {
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn dma_inttcclear(&mut self) -> DmaInttcclearW<'_, DmaInttcclearSpec> {
        DmaInttcclearW::new(self, 0)
    }
}
#[doc = "dma_inttcclear (from bouffalo_sdk lhal)\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_inttcclear::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DmaInttcclearSpec;
impl crate::RegisterSpec for DmaInttcclearSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`dma_inttcclear::W`](W) writer structure"]
impl crate::Writable for DmaInttcclearSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets dma_inttcclear to value 0"]
impl crate::Resettable for DmaInttcclearSpec {}
