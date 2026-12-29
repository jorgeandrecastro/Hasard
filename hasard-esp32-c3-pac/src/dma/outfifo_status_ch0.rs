#[doc = "Register `OUTFIFO_STATUS_CH0` reader"]
pub type R = crate::R<OutfifoStatusCh0Spec>;
#[doc = "Field `OUTFIFO_FULL` reader - L1 Tx FIFO full signal for Tx channel 0."]
pub type OutfifoFullR = crate::BitReader;
#[doc = "Field `OUTFIFO_EMPTY` reader - L1 Tx FIFO empty signal for Tx channel 0."]
pub type OutfifoEmptyR = crate::BitReader;
#[doc = "Field `OUTFIFO_CNT` reader - The register stores the byte number of the data in L1 Tx FIFO for Tx channel 0."]
pub type OutfifoCntR = crate::FieldReader;
#[doc = "Field `OUT_REMAIN_UNDER_1B` reader - reserved"]
pub type OutRemainUnder1bR = crate::BitReader;
#[doc = "Field `OUT_REMAIN_UNDER_2B` reader - reserved"]
pub type OutRemainUnder2bR = crate::BitReader;
#[doc = "Field `OUT_REMAIN_UNDER_3B` reader - reserved"]
pub type OutRemainUnder3bR = crate::BitReader;
#[doc = "Field `OUT_REMAIN_UNDER_4B` reader - reserved"]
pub type OutRemainUnder4bR = crate::BitReader;
impl R {
    #[doc = "Bit 0 - L1 Tx FIFO full signal for Tx channel 0."]
    #[inline(always)]
    pub fn outfifo_full(&self) -> OutfifoFullR {
        OutfifoFullR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - L1 Tx FIFO empty signal for Tx channel 0."]
    #[inline(always)]
    pub fn outfifo_empty(&self) -> OutfifoEmptyR {
        OutfifoEmptyR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:7 - The register stores the byte number of the data in L1 Tx FIFO for Tx channel 0."]
    #[inline(always)]
    pub fn outfifo_cnt(&self) -> OutfifoCntR {
        OutfifoCntR::new(((self.bits >> 2) & 0x3f) as u8)
    }
    #[doc = "Bit 23 - reserved"]
    #[inline(always)]
    pub fn out_remain_under_1b(&self) -> OutRemainUnder1bR {
        OutRemainUnder1bR::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - reserved"]
    #[inline(always)]
    pub fn out_remain_under_2b(&self) -> OutRemainUnder2bR {
        OutRemainUnder2bR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - reserved"]
    #[inline(always)]
    pub fn out_remain_under_3b(&self) -> OutRemainUnder3bR {
        OutRemainUnder3bR::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - reserved"]
    #[inline(always)]
    pub fn out_remain_under_4b(&self) -> OutRemainUnder4bR {
        OutRemainUnder4bR::new(((self.bits >> 26) & 1) != 0)
    }
}
#[doc = "DMA_OUTFIFO_STATUS_CH0_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`outfifo_status_ch0::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct OutfifoStatusCh0Spec;
impl crate::RegisterSpec for OutfifoStatusCh0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`outfifo_status_ch0::R`](R) reader structure"]
impl crate::Readable for OutfifoStatusCh0Spec {}
#[doc = "`reset()` method sets OUTFIFO_STATUS_CH0 to value 0x0780_0002"]
impl crate::Resettable for OutfifoStatusCh0Spec {
    const RESET_VALUE: u32 = 0x0780_0002;
}
