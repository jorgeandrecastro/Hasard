#[doc = "Register `INFIFO_STATUS_CH2` reader"]
pub type R = crate::R<InfifoStatusCh2Spec>;
#[doc = "Field `INFIFO_FULL` reader - L1 Rx FIFO full signal for Rx channel 2."]
pub type InfifoFullR = crate::BitReader;
#[doc = "Field `INFIFO_EMPTY` reader - L1 Rx FIFO empty signal for Rx channel 2."]
pub type InfifoEmptyR = crate::BitReader;
#[doc = "Field `INFIFO_CNT` reader - The register stores the byte number of the data in L1 Rx FIFO for Rx channel 2."]
pub type InfifoCntR = crate::FieldReader;
#[doc = "Field `IN_REMAIN_UNDER_1B` reader - reserved"]
pub type InRemainUnder1bR = crate::BitReader;
#[doc = "Field `IN_REMAIN_UNDER_2B` reader - reserved"]
pub type InRemainUnder2bR = crate::BitReader;
#[doc = "Field `IN_REMAIN_UNDER_3B` reader - reserved"]
pub type InRemainUnder3bR = crate::BitReader;
#[doc = "Field `IN_REMAIN_UNDER_4B` reader - reserved"]
pub type InRemainUnder4bR = crate::BitReader;
#[doc = "Field `IN_BUF_HUNGRY` reader - reserved"]
pub type InBufHungryR = crate::BitReader;
impl R {
    #[doc = "Bit 0 - L1 Rx FIFO full signal for Rx channel 2."]
    #[inline(always)]
    pub fn infifo_full(&self) -> InfifoFullR {
        InfifoFullR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - L1 Rx FIFO empty signal for Rx channel 2."]
    #[inline(always)]
    pub fn infifo_empty(&self) -> InfifoEmptyR {
        InfifoEmptyR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:7 - The register stores the byte number of the data in L1 Rx FIFO for Rx channel 2."]
    #[inline(always)]
    pub fn infifo_cnt(&self) -> InfifoCntR {
        InfifoCntR::new(((self.bits >> 2) & 0x3f) as u8)
    }
    #[doc = "Bit 23 - reserved"]
    #[inline(always)]
    pub fn in_remain_under_1b(&self) -> InRemainUnder1bR {
        InRemainUnder1bR::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - reserved"]
    #[inline(always)]
    pub fn in_remain_under_2b(&self) -> InRemainUnder2bR {
        InRemainUnder2bR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - reserved"]
    #[inline(always)]
    pub fn in_remain_under_3b(&self) -> InRemainUnder3bR {
        InRemainUnder3bR::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - reserved"]
    #[inline(always)]
    pub fn in_remain_under_4b(&self) -> InRemainUnder4bR {
        InRemainUnder4bR::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - reserved"]
    #[inline(always)]
    pub fn in_buf_hungry(&self) -> InBufHungryR {
        InBufHungryR::new(((self.bits >> 27) & 1) != 0)
    }
}
#[doc = "DMA_INFIFO_STATUS_CH2_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`infifo_status_ch2::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct InfifoStatusCh2Spec;
impl crate::RegisterSpec for InfifoStatusCh2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`infifo_status_ch2::R`](R) reader structure"]
impl crate::Readable for InfifoStatusCh2Spec {}
#[doc = "`reset()` method sets INFIFO_STATUS_CH2 to value 0x0780_0003"]
impl crate::Resettable for InfifoStatusCh2Spec {
    const RESET_VALUE: u32 = 0x0780_0003;
}
