#[doc = "Register `fifo_config_1` reader"]
pub type R = crate::R<FifoConfig1Spec>;
#[doc = "Register `fifo_config_1` writer"]
pub type W = crate::W<FifoConfig1Spec>;
#[doc = "Field `transmit_count` reader - Count of available data in transmit FIFO"]
pub type TransmitCountR = crate::FieldReader;
#[doc = "Field `receive_count` reader - Count of available data in receive FIFO"]
pub type ReceiveCountR = crate::FieldReader;
#[doc = "Field `transmit_threshold` reader - Transmit FIFO threshold\n\n DMA request will not be asserted if `transmit_available` is less than this value"]
pub type TransmitThresholdR = crate::FieldReader;
#[doc = "Field `transmit_threshold` writer - Transmit FIFO threshold\n\n DMA request will not be asserted if `transmit_available` is less than this value"]
pub type TransmitThresholdW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `receive_threshold` reader - Receive FIFO threshold\n\n DMA request will not be asserted if `receive_available` is less than this value"]
pub type ReceiveThresholdR = crate::FieldReader;
#[doc = "Field `receive_threshold` writer - Receive FIFO threshold\n\n DMA request will not be asserted if `receive_available` is less than this value"]
pub type ReceiveThresholdW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
impl R {
    #[doc = "Bits 0:4 - Count of available data in transmit FIFO"]
    #[inline(always)]
    pub fn transmit_count(&self) -> TransmitCountR {
        TransmitCountR::new((self.bits & 0x1f) as u8)
    }
    #[doc = "Bits 8:12 - Count of available data in receive FIFO"]
    #[inline(always)]
    pub fn receive_count(&self) -> ReceiveCountR {
        ReceiveCountR::new(((self.bits >> 8) & 0x1f) as u8)
    }
    #[doc = "Bits 16:19 - Transmit FIFO threshold\n\n DMA request will not be asserted if `transmit_available` is less than this value"]
    #[inline(always)]
    pub fn transmit_threshold(&self) -> TransmitThresholdR {
        TransmitThresholdR::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bits 24:27 - Receive FIFO threshold\n\n DMA request will not be asserted if `receive_available` is less than this value"]
    #[inline(always)]
    pub fn receive_threshold(&self) -> ReceiveThresholdR {
        ReceiveThresholdR::new(((self.bits >> 24) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Bits 16:19 - Transmit FIFO threshold\n\n DMA request will not be asserted if `transmit_available` is less than this value"]
    #[inline(always)]
    pub fn transmit_threshold(&mut self) -> TransmitThresholdW<'_, FifoConfig1Spec> {
        TransmitThresholdW::new(self, 16)
    }
    #[doc = "Bits 24:27 - Receive FIFO threshold\n\n DMA request will not be asserted if `receive_available` is less than this value"]
    #[inline(always)]
    pub fn receive_threshold(&mut self) -> ReceiveThresholdW<'_, FifoConfig1Spec> {
        ReceiveThresholdW::new(self, 24)
    }
}
#[doc = "FIFO configuration register 1\n\nYou can [`read`](crate::Reg::read) this register and get [`fifo_config_1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`fifo_config_1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct FifoConfig1Spec;
impl crate::RegisterSpec for FifoConfig1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`fifo_config_1::R`](R) reader structure"]
impl crate::Readable for FifoConfig1Spec {}
#[doc = "`write(|w| ..)` method takes [`fifo_config_1::W`](W) writer structure"]
impl crate::Writable for FifoConfig1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets fifo_config_1 to value 0x10"]
impl crate::Resettable for FifoConfig1Spec {
    const RESET_VALUE: u32 = 0x10;
}
