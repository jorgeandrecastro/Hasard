#[doc = "Register `IN_POP_CH1` reader"]
pub type R = crate::R<InPopCh1Spec>;
#[doc = "Register `IN_POP_CH1` writer"]
pub type W = crate::W<InPopCh1Spec>;
#[doc = "Field `INFIFO_RDATA` reader - This register stores the data popping from DMA FIFO."]
pub type InfifoRdataR = crate::FieldReader<u16>;
#[doc = "Field `INFIFO_POP` reader - Set this bit to pop data from DMA FIFO."]
pub type InfifoPopR = crate::BitReader;
#[doc = "Field `INFIFO_POP` writer - Set this bit to pop data from DMA FIFO."]
pub type InfifoPopW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:11 - This register stores the data popping from DMA FIFO."]
    #[inline(always)]
    pub fn infifo_rdata(&self) -> InfifoRdataR {
        InfifoRdataR::new((self.bits & 0x0fff) as u16)
    }
    #[doc = "Bit 12 - Set this bit to pop data from DMA FIFO."]
    #[inline(always)]
    pub fn infifo_pop(&self) -> InfifoPopR {
        InfifoPopR::new(((self.bits >> 12) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 12 - Set this bit to pop data from DMA FIFO."]
    #[inline(always)]
    pub fn infifo_pop(&mut self) -> InfifoPopW<'_, InPopCh1Spec> {
        InfifoPopW::new(self, 12)
    }
}
#[doc = "DMA_IN_POP_CH1_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`in_pop_ch1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`in_pop_ch1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct InPopCh1Spec;
impl crate::RegisterSpec for InPopCh1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`in_pop_ch1::R`](R) reader structure"]
impl crate::Readable for InPopCh1Spec {}
#[doc = "`write(|w| ..)` method takes [`in_pop_ch1::W`](W) writer structure"]
impl crate::Writable for InPopCh1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets IN_POP_CH1 to value 0x0800"]
impl crate::Resettable for InPopCh1Spec {
    const RESET_VALUE: u32 = 0x0800;
}
