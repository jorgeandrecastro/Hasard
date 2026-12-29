#[doc = "Register `DMA_BLOCK_NUM` reader"]
pub type R = crate::R<DmaBlockNumSpec>;
#[doc = "Register `DMA_BLOCK_NUM` writer"]
pub type W = crate::W<DmaBlockNumSpec>;
#[doc = "Field `DMA_BLOCK_NUM` reader - Dma-sha block number."]
pub type DmaBlockNumR = crate::FieldReader;
#[doc = "Field `DMA_BLOCK_NUM` writer - Dma-sha block number."]
pub type DmaBlockNumW<'a, REG> = crate::FieldWriter<'a, REG, 6>;
impl R {
    #[doc = "Bits 0:5 - Dma-sha block number."]
    #[inline(always)]
    pub fn dma_block_num(&self) -> DmaBlockNumR {
        DmaBlockNumR::new((self.bits & 0x3f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:5 - Dma-sha block number."]
    #[inline(always)]
    pub fn dma_block_num(&mut self) -> DmaBlockNumW<'_, DmaBlockNumSpec> {
        DmaBlockNumW::new(self, 0)
    }
}
#[doc = "DMA configuration register 0.\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_block_num::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_block_num::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DmaBlockNumSpec;
impl crate::RegisterSpec for DmaBlockNumSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dma_block_num::R`](R) reader structure"]
impl crate::Readable for DmaBlockNumSpec {}
#[doc = "`write(|w| ..)` method takes [`dma_block_num::W`](W) writer structure"]
impl crate::Writable for DmaBlockNumSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DMA_BLOCK_NUM to value 0"]
impl crate::Resettable for DmaBlockNumSpec {}
