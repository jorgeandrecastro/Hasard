#[doc = "Register `DMA_CH0_INT_MAP` reader"]
pub type R = crate::R<DmaCh0IntMapSpec>;
#[doc = "Register `DMA_CH0_INT_MAP` writer"]
pub type W = crate::W<DmaCh0IntMapSpec>;
#[doc = "Field `DMA_CH0_INT_MAP` reader - reg_core0_dma_ch0_int_map"]
pub type DmaCh0IntMapR = crate::FieldReader;
#[doc = "Field `DMA_CH0_INT_MAP` writer - reg_core0_dma_ch0_int_map"]
pub type DmaCh0IntMapW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
impl R {
    #[doc = "Bits 0:4 - reg_core0_dma_ch0_int_map"]
    #[inline(always)]
    pub fn dma_ch0_int_map(&self) -> DmaCh0IntMapR {
        DmaCh0IntMapR::new((self.bits & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:4 - reg_core0_dma_ch0_int_map"]
    #[inline(always)]
    pub fn dma_ch0_int_map(&mut self) -> DmaCh0IntMapW<'_, DmaCh0IntMapSpec> {
        DmaCh0IntMapW::new(self, 0)
    }
}
#[doc = "dma ch0 intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_ch0_int_map::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_ch0_int_map::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DmaCh0IntMapSpec;
impl crate::RegisterSpec for DmaCh0IntMapSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dma_ch0_int_map::R`](R) reader structure"]
impl crate::Readable for DmaCh0IntMapSpec {}
#[doc = "`write(|w| ..)` method takes [`dma_ch0_int_map::W`](W) writer structure"]
impl crate::Writable for DmaCh0IntMapSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DMA_CH0_INT_MAP to value 0"]
impl crate::Resettable for DmaCh0IntMapSpec {}
