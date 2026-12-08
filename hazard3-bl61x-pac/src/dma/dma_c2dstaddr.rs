#[doc = "Register `dma_c2dstaddr` reader"]
pub type R = crate::R<DmaC2dstaddrSpec>;
#[doc = "Register `dma_c2dstaddr` writer"]
pub type W = crate::W<DmaC2dstaddrSpec>;
#[doc = "Field `dma_dstaddr` reader - "]
pub type DmaDstaddrR = crate::FieldReader<u32>;
#[doc = "Field `dma_dstaddr` writer - "]
pub type DmaDstaddrW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31"]
    #[inline(always)]
    pub fn dma_dstaddr(&self) -> DmaDstaddrR {
        DmaDstaddrR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31"]
    #[inline(always)]
    pub fn dma_dstaddr(&mut self) -> DmaDstaddrW<'_, DmaC2dstaddrSpec> {
        DmaDstaddrW::new(self, 0)
    }
}
#[doc = "DMA channel 2 destination address (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_c2dstaddr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_c2dstaddr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DmaC2dstaddrSpec;
impl crate::RegisterSpec for DmaC2dstaddrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dma_c2dstaddr::R`](R) reader structure"]
impl crate::Readable for DmaC2dstaddrSpec {}
#[doc = "`write(|w| ..)` method takes [`dma_c2dstaddr::W`](W) writer structure"]
impl crate::Writable for DmaC2dstaddrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets dma_c2dstaddr to value 0"]
impl crate::Resettable for DmaC2dstaddrSpec {}
