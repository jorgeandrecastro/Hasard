#[doc = "Register `RX_MESSAGE_CNT` reader"]
pub type R = crate::R<RxMessageCntSpec>;
#[doc = "Field `RX_MESSAGE_COUNTER` reader - This register reflects the number of messages available within the RX FIFO."]
pub type RxMessageCounterR = crate::FieldReader;
impl R {
    #[doc = "Bits 0:6 - This register reflects the number of messages available within the RX FIFO."]
    #[inline(always)]
    pub fn rx_message_counter(&self) -> RxMessageCounterR {
        RxMessageCounterR::new((self.bits & 0x7f) as u8)
    }
}
#[doc = "Receive Message Counter Register\n\nYou can [`read`](crate::Reg::read) this register and get [`rx_message_cnt::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RxMessageCntSpec;
impl crate::RegisterSpec for RxMessageCntSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rx_message_cnt::R`](R) reader structure"]
impl crate::Readable for RxMessageCntSpec {}
#[doc = "`reset()` method sets RX_MESSAGE_CNT to value 0"]
impl crate::Resettable for RxMessageCntSpec {}
