#[doc = "Register `fifo_config` reader"]
pub type R = crate::R<FifoConfigSpec>;
#[doc = "Register `fifo_config` writer"]
pub type W = crate::W<FifoConfigSpec>;
#[doc = "Field `tx_fifo_threshold` reader - "]
pub type TxFifoThresholdR = crate::FieldReader;
#[doc = "Field `tx_fifo_threshold` writer - "]
pub type TxFifoThresholdW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `rx_fifo_threshold` reader - "]
pub type RxFifoThresholdR = crate::FieldReader;
#[doc = "Field `rx_fifo_threshold` writer - "]
pub type RxFifoThresholdW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `rx_stop_detect_time` reader - "]
pub type RxStopDetectTimeR = crate::FieldReader;
#[doc = "Field `rx_stop_detect_time` writer - "]
pub type RxStopDetectTimeW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn tx_fifo_threshold(&self) -> TxFifoThresholdR {
        TxFifoThresholdR::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15"]
    #[inline(always)]
    pub fn rx_fifo_threshold(&self) -> RxFifoThresholdR {
        RxFifoThresholdR::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:17"]
    #[inline(always)]
    pub fn rx_stop_detect_time(&self) -> RxStopDetectTimeR {
        RxStopDetectTimeR::new(((self.bits >> 16) & 3) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn tx_fifo_threshold(&mut self) -> TxFifoThresholdW<'_, FifoConfigSpec> {
        TxFifoThresholdW::new(self, 0)
    }
    #[doc = "Bits 8:15"]
    #[inline(always)]
    pub fn rx_fifo_threshold(&mut self) -> RxFifoThresholdW<'_, FifoConfigSpec> {
        RxFifoThresholdW::new(self, 8)
    }
    #[doc = "Bits 16:17"]
    #[inline(always)]
    pub fn rx_stop_detect_time(&mut self) -> RxStopDetectTimeW<'_, FifoConfigSpec> {
        RxStopDetectTimeW::new(self, 16)
    }
}
#[doc = "fifo_config register\n\nYou can [`read`](crate::Reg::read) this register and get [`fifo_config::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`fifo_config::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct FifoConfigSpec;
impl crate::RegisterSpec for FifoConfigSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`fifo_config::R`](R) reader structure"]
impl crate::Readable for FifoConfigSpec {}
#[doc = "`write(|w| ..)` method takes [`fifo_config::W`](W) writer structure"]
impl crate::Writable for FifoConfigSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets fifo_config to value 0"]
impl crate::Resettable for FifoConfigSpec {}
