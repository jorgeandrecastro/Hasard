#[doc = "Register `INT_RAW` reader"]
pub type R = crate::R<IntRawSpec>;
#[doc = "Field `RXFIFO_WM_INT_RAW` reader - reg_rxfifo_wm_int_raw"]
pub type RxfifoWmIntRawR = crate::BitReader;
#[doc = "Field `TXFIFO_WM_INT_RAW` reader - reg_txfifo_wm_int_raw"]
pub type TxfifoWmIntRawR = crate::BitReader;
#[doc = "Field `RXFIFO_OVF_INT_RAW` reader - reg_rxfifo_ovf_int_raw"]
pub type RxfifoOvfIntRawR = crate::BitReader;
#[doc = "Field `END_DETECT_INT_RAW` reader - reg_end_detect_int_raw"]
pub type EndDetectIntRawR = crate::BitReader;
#[doc = "Field `BYTE_TRANS_DONE_INT_RAW` reader - reg_byte_trans_done_int_raw"]
pub type ByteTransDoneIntRawR = crate::BitReader;
#[doc = "Field `ARBITRATION_LOST_INT_RAW` reader - reg_arbitration_lost_int_raw"]
pub type ArbitrationLostIntRawR = crate::BitReader;
#[doc = "Field `MST_TXFIFO_UDF_INT_RAW` reader - reg_mst_txfifo_udf_int_raw"]
pub type MstTxfifoUdfIntRawR = crate::BitReader;
#[doc = "Field `TRANS_COMPLETE_INT_RAW` reader - reg_trans_complete_int_raw"]
pub type TransCompleteIntRawR = crate::BitReader;
#[doc = "Field `TIME_OUT_INT_RAW` reader - reg_time_out_int_raw"]
pub type TimeOutIntRawR = crate::BitReader;
#[doc = "Field `TRANS_START_INT_RAW` reader - reg_trans_start_int_raw"]
pub type TransStartIntRawR = crate::BitReader;
#[doc = "Field `NACK_INT_RAW` reader - reg_nack_int_raw"]
pub type NackIntRawR = crate::BitReader;
#[doc = "Field `TXFIFO_OVF_INT_RAW` reader - reg_txfifo_ovf_int_raw"]
pub type TxfifoOvfIntRawR = crate::BitReader;
#[doc = "Field `RXFIFO_UDF_INT_RAW` reader - reg_rxfifo_udf_int_raw"]
pub type RxfifoUdfIntRawR = crate::BitReader;
#[doc = "Field `SCL_ST_TO_INT_RAW` reader - reg_scl_st_to_int_raw"]
pub type SclStToIntRawR = crate::BitReader;
#[doc = "Field `SCL_MAIN_ST_TO_INT_RAW` reader - reg_scl_main_st_to_int_raw"]
pub type SclMainStToIntRawR = crate::BitReader;
#[doc = "Field `DET_START_INT_RAW` reader - reg_det_start_int_raw"]
pub type DetStartIntRawR = crate::BitReader;
#[doc = "Field `SLAVE_STRETCH_INT_RAW` reader - reg_slave_stretch_int_raw"]
pub type SlaveStretchIntRawR = crate::BitReader;
#[doc = "Field `GENERAL_CALL_INT_RAW` reader - reg_general_call_int_raw"]
pub type GeneralCallIntRawR = crate::BitReader;
impl R {
    #[doc = "Bit 0 - reg_rxfifo_wm_int_raw"]
    #[inline(always)]
    pub fn rxfifo_wm_int_raw(&self) -> RxfifoWmIntRawR {
        RxfifoWmIntRawR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - reg_txfifo_wm_int_raw"]
    #[inline(always)]
    pub fn txfifo_wm_int_raw(&self) -> TxfifoWmIntRawR {
        TxfifoWmIntRawR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - reg_rxfifo_ovf_int_raw"]
    #[inline(always)]
    pub fn rxfifo_ovf_int_raw(&self) -> RxfifoOvfIntRawR {
        RxfifoOvfIntRawR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - reg_end_detect_int_raw"]
    #[inline(always)]
    pub fn end_detect_int_raw(&self) -> EndDetectIntRawR {
        EndDetectIntRawR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - reg_byte_trans_done_int_raw"]
    #[inline(always)]
    pub fn byte_trans_done_int_raw(&self) -> ByteTransDoneIntRawR {
        ByteTransDoneIntRawR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - reg_arbitration_lost_int_raw"]
    #[inline(always)]
    pub fn arbitration_lost_int_raw(&self) -> ArbitrationLostIntRawR {
        ArbitrationLostIntRawR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - reg_mst_txfifo_udf_int_raw"]
    #[inline(always)]
    pub fn mst_txfifo_udf_int_raw(&self) -> MstTxfifoUdfIntRawR {
        MstTxfifoUdfIntRawR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - reg_trans_complete_int_raw"]
    #[inline(always)]
    pub fn trans_complete_int_raw(&self) -> TransCompleteIntRawR {
        TransCompleteIntRawR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - reg_time_out_int_raw"]
    #[inline(always)]
    pub fn time_out_int_raw(&self) -> TimeOutIntRawR {
        TimeOutIntRawR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - reg_trans_start_int_raw"]
    #[inline(always)]
    pub fn trans_start_int_raw(&self) -> TransStartIntRawR {
        TransStartIntRawR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - reg_nack_int_raw"]
    #[inline(always)]
    pub fn nack_int_raw(&self) -> NackIntRawR {
        NackIntRawR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - reg_txfifo_ovf_int_raw"]
    #[inline(always)]
    pub fn txfifo_ovf_int_raw(&self) -> TxfifoOvfIntRawR {
        TxfifoOvfIntRawR::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - reg_rxfifo_udf_int_raw"]
    #[inline(always)]
    pub fn rxfifo_udf_int_raw(&self) -> RxfifoUdfIntRawR {
        RxfifoUdfIntRawR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - reg_scl_st_to_int_raw"]
    #[inline(always)]
    pub fn scl_st_to_int_raw(&self) -> SclStToIntRawR {
        SclStToIntRawR::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - reg_scl_main_st_to_int_raw"]
    #[inline(always)]
    pub fn scl_main_st_to_int_raw(&self) -> SclMainStToIntRawR {
        SclMainStToIntRawR::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - reg_det_start_int_raw"]
    #[inline(always)]
    pub fn det_start_int_raw(&self) -> DetStartIntRawR {
        DetStartIntRawR::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - reg_slave_stretch_int_raw"]
    #[inline(always)]
    pub fn slave_stretch_int_raw(&self) -> SlaveStretchIntRawR {
        SlaveStretchIntRawR::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - reg_general_call_int_raw"]
    #[inline(always)]
    pub fn general_call_int_raw(&self) -> GeneralCallIntRawR {
        GeneralCallIntRawR::new(((self.bits >> 17) & 1) != 0)
    }
}
#[doc = "I2C_INT_RAW_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`int_raw::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IntRawSpec;
impl crate::RegisterSpec for IntRawSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`int_raw::R`](R) reader structure"]
impl crate::Readable for IntRawSpec {}
#[doc = "`reset()` method sets INT_RAW to value 0x02"]
impl crate::Resettable for IntRawSpec {
    const RESET_VALUE: u32 = 0x02;
}
