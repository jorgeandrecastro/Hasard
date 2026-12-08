#[doc = "Register `dma_c2lli` reader"]
pub type R = crate::R<DmaC2lliSpec>;
#[doc = "Register `dma_c2lli` writer"]
pub type W = crate::W<DmaC2lliSpec>;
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
    pub fn dma_lli(&mut self) -> DmaLliW<'_, DmaC2lliSpec> {
        DmaLliW::new(self, 0)
    }
}
#[doc = "DMA channel 2 linked list item (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_c2lli::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_c2lli::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DmaC2lliSpec;
impl crate::RegisterSpec for DmaC2lliSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dma_c2lli::R`](R) reader structure"]
impl crate::Readable for DmaC2lliSpec {}
#[doc = "`write(|w| ..)` method takes [`dma_c2lli::W`](W) writer structure"]
impl crate::Writable for DmaC2lliSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets dma_c2lli to value 0"]
impl crate::Resettable for DmaC2lliSpec {}
