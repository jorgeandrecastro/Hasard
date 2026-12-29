#[doc = "Register `DMA_CH2_INT_MAP` reader"]
pub type R = crate::R<DmaCh2IntMapSpec>;
#[doc = "Register `DMA_CH2_INT_MAP` writer"]
pub type W = crate::W<DmaCh2IntMapSpec>;
#[doc = "Field `DMA_CH2_INT_MAP` reader - reg_core0_dma_ch2_int_map"]
pub type DmaCh2IntMapR = crate::FieldReader;
#[doc = "Field `DMA_CH2_INT_MAP` writer - reg_core0_dma_ch2_int_map"]
pub type DmaCh2IntMapW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
impl R {
    #[doc = "Bits 0:4 - reg_core0_dma_ch2_int_map"]
    #[inline(always)]
    pub fn dma_ch2_int_map(&self) -> DmaCh2IntMapR {
        DmaCh2IntMapR::new((self.bits & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:4 - reg_core0_dma_ch2_int_map"]
    #[inline(always)]
    pub fn dma_ch2_int_map(&mut self) -> DmaCh2IntMapW<'_, DmaCh2IntMapSpec> {
        DmaCh2IntMapW::new(self, 0)
    }
}
#[doc = "dma ch2 intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_ch2_int_map::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_ch2_int_map::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DmaCh2IntMapSpec;
impl crate::RegisterSpec for DmaCh2IntMapSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dma_ch2_int_map::R`](R) reader structure"]
impl crate::Readable for DmaCh2IntMapSpec {}
#[doc = "`write(|w| ..)` method takes [`dma_ch2_int_map::W`](W) writer structure"]
impl crate::Writable for DmaCh2IntMapSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DMA_CH2_INT_MAP to value 0"]
impl crate::Resettable for DmaCh2IntMapSpec {}
