#[doc = "Register `dma_c3srcaddr` reader"]
pub type R = crate::R<DmaC3srcaddrSpec>;
#[doc = "Register `dma_c3srcaddr` writer"]
pub type W = crate::W<DmaC3srcaddrSpec>;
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
    pub fn dma_srcaddr(&mut self) -> DmaSrcaddrW<'_, DmaC3srcaddrSpec> {
        DmaSrcaddrW::new(self, 0)
    }
}
#[doc = "DMA channel 3 source address (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_c3srcaddr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_c3srcaddr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DmaC3srcaddrSpec;
impl crate::RegisterSpec for DmaC3srcaddrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dma_c3srcaddr::R`](R) reader structure"]
impl crate::Readable for DmaC3srcaddrSpec {}
#[doc = "`write(|w| ..)` method takes [`dma_c3srcaddr::W`](W) writer structure"]
impl crate::Writable for DmaC3srcaddrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets dma_c3srcaddr to value 0"]
impl crate::Resettable for DmaC3srcaddrSpec {}
