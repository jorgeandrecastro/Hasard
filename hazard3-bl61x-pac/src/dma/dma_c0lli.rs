#[doc = "Register `dma_c0lli` reader"]
pub type R = crate::R<DmaC0lliSpec>;
#[doc = "Register `dma_c0lli` writer"]
pub type W = crate::W<DmaC0lliSpec>;
#[doc = "Field `dma_lli` reader - "]
pub type DmaLliR = crate::FieldReader<u32>;
#[doc = "Field `dma_lli` writer - "]
pub type DmaLliW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31"]
    #[inline(always)]
    pub fn dma_lli(&self) -> DmaLliR {
        DmaLliR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31"]
    #[inline(always)]
    pub fn dma_lli(&mut self) -> DmaLliW<'_, DmaC0lliSpec> {
        DmaLliW::new(self, 0)
    }
}
#[doc = "DMA channel 0 linked list item (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_c0lli::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_c0lli::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DmaC0lliSpec;
impl crate::RegisterSpec for DmaC0lliSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dma_c0lli::R`](R) reader structure"]
impl crate::Readable for DmaC0lliSpec {}
#[doc = "`write(|w| ..)` method takes [`dma_c0lli::W`](W) writer structure"]
impl crate::Writable for DmaC0lliSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets dma_c0lli to value 0"]
impl crate::Resettable for DmaC0lliSpec {}
