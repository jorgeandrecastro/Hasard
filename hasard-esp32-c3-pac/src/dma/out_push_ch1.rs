#[doc = "Register `OUT_PUSH_CH1` reader"]
pub type R = crate::R<OutPushCh1Spec>;
#[doc = "Register `OUT_PUSH_CH1` writer"]
pub type W = crate::W<OutPushCh1Spec>;
#[doc = "Field `OUTFIFO_WDATA` reader - This register stores the data that need to be pushed into DMA FIFO."]
pub type OutfifoWdataR = crate::FieldReader<u16>;
#[doc = "Field `OUTFIFO_WDATA` writer - This register stores the data that need to be pushed into DMA FIFO."]
pub type OutfifoWdataW<'a, REG> = crate::FieldWriter<'a, REG, 9, u16>;
#[doc = "Field `OUTFIFO_PUSH` reader - Set this bit to push data into DMA FIFO."]
pub type OutfifoPushR = crate::BitReader;
#[doc = "Field `OUTFIFO_PUSH` writer - Set this bit to push data into DMA FIFO."]
pub type OutfifoPushW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:8 - This register stores the data that need to be pushed into DMA FIFO."]
    #[inline(always)]
    pub fn outfifo_wdata(&self) -> OutfifoWdataR {
        OutfifoWdataR::new((self.bits & 0x01ff) as u16)
    }
    #[doc = "Bit 9 - Set this bit to push data into DMA FIFO."]
    #[inline(always)]
    pub fn outfifo_push(&self) -> OutfifoPushR {
        OutfifoPushR::new(((self.bits >> 9) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:8 - This register stores the data that need to be pushed into DMA FIFO."]
    #[inline(always)]
    pub fn outfifo_wdata(&mut self) -> OutfifoWdataW<'_, OutPushCh1Spec> {
        OutfifoWdataW::new(self, 0)
    }
    #[doc = "Bit 9 - Set this bit to push data into DMA FIFO."]
    #[inline(always)]
    pub fn outfifo_push(&mut self) -> OutfifoPushW<'_, OutPushCh1Spec> {
        OutfifoPushW::new(self, 9)
    }
}
#[doc = "DMA_OUT_PUSH_CH1_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`out_push_ch1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`out_push_ch1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct OutPushCh1Spec;
impl crate::RegisterSpec for OutPushCh1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`out_push_ch1::R`](R) reader structure"]
impl crate::Readable for OutPushCh1Spec {}
#[doc = "`write(|w| ..)` method takes [`out_push_ch1::W`](W) writer structure"]
impl crate::Writable for OutPushCh1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets OUT_PUSH_CH1 to value 0"]
impl crate::Resettable for OutPushCh1Spec {}
