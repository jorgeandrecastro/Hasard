#[doc = "Register `INT_STATUS` reader"]
pub type R = crate::R<IntStatusSpec>;
#[doc = "Field `RXFIFO_WM_INT_ST` reader - reg_rxfifo_wm_int_st"]
pub type RxfifoWmIntStR = crate::BitReader;
#[doc = "Field `TXFIFO_WM_INT_ST` reader - reg_txfifo_wm_int_st"]
pub type TxfifoWmIntStR = crate::BitReader;
#[doc = "Field `RXFIFO_OVF_INT_ST` reader - reg_rxfifo_ovf_int_st"]
pub type RxfifoOvfIntStR = crate::BitReader;
#[doc = "Field `END_DETECT_INT_ST` reader - reg_end_detect_int_st"]
pub type EndDetectIntStR = crate::BitReader;
#[doc = "Field `BYTE_TRANS_DONE_INT_ST` reader - reg_byte_trans_done_int_st"]
pub type ByteTransDoneIntStR = crate::BitReader;
#[doc = "Field `ARBITRATION_LOST_INT_ST` reader - reg_arbitration_lost_int_st"]
pub type ArbitrationLostIntStR = crate::BitReader;
#[doc = "Field `MST_TXFIFO_UDF_INT_ST` reader - reg_mst_txfifo_udf_int_st"]
pub type MstTxfifoUdfIntStR = crate::BitReader;
#[doc = "Field `TRANS_COMPLETE_INT_ST` reader - reg_trans_complete_int_st"]
pub type TransCompleteIntStR = crate::BitReader;
#[doc = "Field `TIME_OUT_INT_ST` reader - reg_time_out_int_st"]
pub type TimeOutIntStR = crate::BitReader;
#[doc = "Field `TRANS_START_INT_ST` reader - reg_trans_start_int_st"]
pub type TransStartIntStR = crate::BitReader;
#[doc = "Field `NACK_INT_ST` reader - reg_nack_int_st"]
pub type NackIntStR = crate::BitReader;
#[doc = "Field `TXFIFO_OVF_INT_ST` reader - reg_txfifo_ovf_int_st"]
pub type TxfifoOvfIntStR = crate::BitReader;
#[doc = "Field `RXFIFO_UDF_INT_ST` reader - reg_rxfifo_udf_int_st"]
pub type RxfifoUdfIntStR = crate::BitReader;
#[doc = "Field `SCL_ST_TO_INT_ST` reader - reg_scl_st_to_int_st"]
pub type SclStToIntStR = crate::BitReader;
#[doc = "Field `SCL_MAIN_ST_TO_INT_ST` reader - reg_scl_main_st_to_int_st"]
pub type SclMainStToIntStR = crate::BitReader;
#[doc = "Field `DET_START_INT_ST` reader - reg_det_start_int_st"]
pub type DetStartIntStR = crate::BitReader;
#[doc = "Field `SLAVE_STRETCH_INT_ST` reader - reg_slave_stretch_int_st"]
pub type SlaveStretchIntStR = crate::BitReader;
#[doc = "Field `GENERAL_CALL_INT_ST` reader - reg_general_call_int_st"]
pub type GeneralCallIntStR = crate::BitReader;
impl R {
    #[doc = "Bit 0 - reg_rxfifo_wm_int_st"]
    #[inline(always)]
    pub fn rxfifo_wm_int_st(&self) -> RxfifoWmIntStR {
        RxfifoWmIntStR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - reg_txfifo_wm_int_st"]
    #[inline(always)]
    pub fn txfifo_wm_int_st(&self) -> TxfifoWmIntStR {
        TxfifoWmIntStR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - reg_rxfifo_ovf_int_st"]
    #[inline(always)]
    pub fn rxfifo_ovf_int_st(&self) -> RxfifoOvfIntStR {
        RxfifoOvfIntStR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - reg_end_detect_int_st"]
    #[inline(always)]
    pub fn end_detect_int_st(&self) -> EndDetectIntStR {
        EndDetectIntStR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - reg_byte_trans_done_int_st"]
    #[inline(always)]
    pub fn byte_trans_done_int_st(&self) -> ByteTransDoneIntStR {
        ByteTransDoneIntStR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - reg_arbitration_lost_int_st"]
    #[inline(always)]
    pub fn arbitration_lost_int_st(&self) -> ArbitrationLostIntStR {
        ArbitrationLostIntStR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - reg_mst_txfifo_udf_int_st"]
    #[inline(always)]
    pub fn mst_txfifo_udf_int_st(&self) -> MstTxfifoUdfIntStR {
        MstTxfifoUdfIntStR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - reg_trans_complete_int_st"]
    #[inline(always)]
    pub fn trans_complete_int_st(&self) -> TransCompleteIntStR {
        TransCompleteIntStR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - reg_time_out_int_st"]
    #[inline(always)]
    pub fn time_out_int_st(&self) -> TimeOutIntStR {
        TimeOutIntStR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - reg_trans_start_int_st"]
    #[inline(always)]
    pub fn trans_start_int_st(&self) -> TransStartIntStR {
        TransStartIntStR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - reg_nack_int_st"]
    #[inline(always)]
    pub fn nack_int_st(&self) -> NackIntStR {
        NackIntStR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - reg_txfifo_ovf_int_st"]
    #[inline(always)]
    pub fn txfifo_ovf_int_st(&self) -> TxfifoOvfIntStR {
        TxfifoOvfIntStR::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - reg_rxfifo_udf_int_st"]
    #[inline(always)]
    pub fn rxfifo_udf_int_st(&self) -> RxfifoUdfIntStR {
        RxfifoUdfIntStR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - reg_scl_st_to_int_st"]
    #[inline(always)]
    pub fn scl_st_to_int_st(&self) -> SclStToIntStR {
        SclStToIntStR::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - reg_scl_main_st_to_int_st"]
    #[inline(always)]
    pub fn scl_main_st_to_int_st(&self) -> SclMainStToIntStR {
        SclMainStToIntStR::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - reg_det_start_int_st"]
    #[inline(always)]
    pub fn det_start_int_st(&self) -> DetStartIntStR {
        DetStartIntStR::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - reg_slave_stretch_int_st"]
    #[inline(always)]
    pub fn slave_stretch_int_st(&self) -> SlaveStretchIntStR {
        SlaveStretchIntStR::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - reg_general_call_int_st"]
    #[inline(always)]
    pub fn general_call_int_st(&self) -> GeneralCallIntStR {
        GeneralCallIntStR::new(((self.bits >> 17) & 1) != 0)
    }
}
#[doc = "I2C_INT_STATUS_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`int_status::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IntStatusSpec;
impl crate::RegisterSpec for IntStatusSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`int_status::R`](R) reader structure"]
impl crate::Readable for IntStatusSpec {}
#[doc = "`reset()` method sets INT_STATUS to value 0"]
impl crate::Resettable for IntStatusSpec {}
