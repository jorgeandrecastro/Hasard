#[doc = "Register `dma_c2srcaddr` reader"]
pub type R = crate::R<DmaC2srcaddrSpec>;
#[doc = "Register `dma_c2srcaddr` writer"]
pub type W = crate::W<DmaC2srcaddrSpec>;
#[doc = "Field `dma_srcaddr` reader - "]
pub type DmaSrcaddrR = crate::FieldReader<u32>;
#[doc = "Field `dma_srcaddr` writer - "]
pub type DmaSrcaddrW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31"]
    #[inline(always)]
    pub fn dma_srcaddr(&self) -> DmaSrcaddrR {
        DmaSrcaddrR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31"]
    #[inline(always)]
    pub fn dma_srcaddr(&mut self) -> DmaSrcaddrW<'_, DmaC2srcaddrSpec> {
        DmaSrcaddrW::new(self, 0)
    }
}
#[doc = "DMA channel 2 source address (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_c2srcaddr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_c2srcaddr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DmaC2srcaddrSpec;
impl crate::RegisterSpec for DmaC2srcaddrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dma_c2srcaddr::R`](R) reader structure"]
impl crate::Readable for DmaC2srcaddrSpec {}
#[doc = "`write(|w| ..)` method takes [`dma_c2srcaddr::W`](W) writer structure"]
impl crate::Writable for DmaC2srcaddrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets dma_c2srcaddr to value 0"]
impl crate::Resettable for DmaC2srcaddrSpec {}
