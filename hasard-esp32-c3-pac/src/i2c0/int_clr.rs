#[doc = "Register `INT_CLR` writer"]
pub type W = crate::W<IntClrSpec>;
#[doc = "Field `RXFIFO_WM_INT_CLR` writer - reg_rxfifo_wm_int_clr"]
pub type RxfifoWmIntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `TXFIFO_WM_INT_CLR` writer - reg_txfifo_wm_int_clr"]
pub type TxfifoWmIntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RXFIFO_OVF_INT_CLR` writer - reg_rxfifo_ovf_int_clr"]
pub type RxfifoOvfIntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `END_DETECT_INT_CLR` writer - reg_end_detect_int_clr"]
pub type EndDetectIntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `BYTE_TRANS_DONE_INT_CLR` writer - reg_byte_trans_done_int_clr"]
pub type ByteTransDoneIntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ARBITRATION_LOST_INT_CLR` writer - reg_arbitration_lost_int_clr"]
pub type ArbitrationLostIntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `MST_TXFIFO_UDF_INT_CLR` writer - reg_mst_txfifo_udf_int_clr"]
pub type MstTxfifoUdfIntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `TRANS_COMPLETE_INT_CLR` writer - reg_trans_complete_int_clr"]
pub type TransCompleteIntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `TIME_OUT_INT_CLR` writer - reg_time_out_int_clr"]
pub type TimeOutIntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `TRANS_START_INT_CLR` writer - reg_trans_start_int_clr"]
pub type TransStartIntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `NACK_INT_CLR` writer - reg_nack_int_clr"]
pub type NackIntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `TXFIFO_OVF_INT_CLR` writer - reg_txfifo_ovf_int_clr"]
pub type TxfifoOvfIntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RXFIFO_UDF_INT_CLR` writer - reg_rxfifo_udf_int_clr"]
pub type RxfifoUdfIntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SCL_ST_TO_INT_CLR` writer - reg_scl_st_to_int_clr"]
pub type SclStToIntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SCL_MAIN_ST_TO_INT_CLR` writer - reg_scl_main_st_to_int_clr"]
pub type SclMainStToIntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `DET_START_INT_CLR` writer - reg_det_start_int_clr"]
pub type DetStartIntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SLAVE_STRETCH_INT_CLR` writer - reg_slave_stretch_int_clr"]
pub type SlaveStretchIntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `GENERAL_CALL_INT_CLR` writer - reg_general_call_int_clr"]
pub type GeneralCallIntClrW<'a, REG> = crate::BitWriter<'a, REG>;
impl W {
    #[doc = "Bit 0 - reg_rxfifo_wm_int_clr"]
    #[inline(always)]
    pub fn rxfifo_wm_int_clr(&mut self) -> RxfifoWmIntClrW<'_, IntClrSpec> {
        RxfifoWmIntClrW::new(self, 0)
    }
    #[doc = "Bit 1 - reg_txfifo_wm_int_clr"]
    #[inline(always)]
    pub fn txfifo_wm_int_clr(&mut self) -> TxfifoWmIntClrW<'_, IntClrSpec> {
        TxfifoWmIntClrW::new(self, 1)
    }
    #[doc = "Bit 2 - reg_rxfifo_ovf_int_clr"]
    #[inline(always)]
    pub fn rxfifo_ovf_int_clr(&mut self) -> RxfifoOvfIntClrW<'_, IntClrSpec> {
        RxfifoOvfIntClrW::new(self, 2)
    }
    #[doc = "Bit 3 - reg_end_detect_int_clr"]
    #[inline(always)]
    pub fn end_detect_int_clr(&mut self) -> EndDetectIntClrW<'_, IntClrSpec> {
        EndDetectIntClrW::new(self, 3)
    }
    #[doc = "Bit 4 - reg_byte_trans_done_int_clr"]
    #[inline(always)]
    pub fn byte_trans_done_int_clr(&mut self) -> ByteTransDoneIntClrW<'_, IntClrSpec> {
        ByteTransDoneIntClrW::new(self, 4)
    }
    #[doc = "Bit 5 - reg_arbitration_lost_int_clr"]
    #[inline(always)]
    pub fn arbitration_lost_int_clr(&mut self) -> ArbitrationLostIntClrW<'_, IntClrSpec> {
        ArbitrationLostIntClrW::new(self, 5)
    }
    #[doc = "Bit 6 - reg_mst_txfifo_udf_int_clr"]
    #[inline(always)]
    pub fn mst_txfifo_udf_int_clr(&mut self) -> MstTxfifoUdfIntClrW<'_, IntClrSpec> {
        MstTxfifoUdfIntClrW::new(self, 6)
    }
    #[doc = "Bit 7 - reg_trans_complete_int_clr"]
    #[inline(always)]
    pub fn trans_complete_int_clr(&mut self) -> TransCompleteIntClrW<'_, IntClrSpec> {
        TransCompleteIntClrW::new(self, 7)
    }
    #[doc = "Bit 8 - reg_time_out_int_clr"]
    #[inline(always)]
    pub fn time_out_int_clr(&mut self) -> TimeOutIntClrW<'_, IntClrSpec> {
        TimeOutIntClrW::new(self, 8)
    }
    #[doc = "Bit 9 - reg_trans_start_int_clr"]
    #[inline(always)]
    pub fn trans_start_int_clr(&mut self) -> TransStartIntClrW<'_, IntClrSpec> {
        TransStartIntClrW::new(self, 9)
    }
    #[doc = "Bit 10 - reg_nack_int_clr"]
    #[inline(always)]
    pub fn nack_int_clr(&mut self) -> NackIntClrW<'_, IntClrSpec> {
        NackIntClrW::new(self, 10)
    }
    #[doc = "Bit 11 - reg_txfifo_ovf_int_clr"]
    #[inline(always)]
    pub fn txfifo_ovf_int_clr(&mut self) -> TxfifoOvfIntClrW<'_, IntClrSpec> {
        TxfifoOvfIntClrW::new(self, 11)
    }
    #[doc = "Bit 12 - reg_rxfifo_udf_int_clr"]
    #[inline(always)]
    pub fn rxfifo_udf_int_clr(&mut self) -> RxfifoUdfIntClrW<'_, IntClrSpec> {
        RxfifoUdfIntClrW::new(self, 12)
    }
    #[doc = "Bit 13 - reg_scl_st_to_int_clr"]
    #[inline(always)]
    pub fn scl_st_to_int_clr(&mut self) -> SclStToIntClrW<'_, IntClrSpec> {
        SclStToIntClrW::new(self, 13)
    }
    #[doc = "Bit 14 - reg_scl_main_st_to_int_clr"]
    #[inline(always)]
    pub fn scl_main_st_to_int_clr(&mut self) -> SclMainStToIntClrW<'_, IntClrSpec> {
        SclMainStToIntClrW::new(self, 14)
    }
    #[doc = "Bit 15 - reg_det_start_int_clr"]
    #[inline(always)]
    pub fn det_start_int_clr(&mut self) -> DetStartIntClrW<'_, IntClrSpec> {
        DetStartIntClrW::new(self, 15)
    }
    #[doc = "Bit 16 - reg_slave_stretch_int_clr"]
    #[inline(always)]
    pub fn slave_stretch_int_clr(&mut self) -> SlaveStretchIntClrW<'_, IntClrSpec> {
        SlaveStretchIntClrW::new(self, 16)
    }
    #[doc = "Bit 17 - reg_general_call_int_clr"]
    #[inline(always)]
    pub fn general_call_int_clr(&mut self) -> GeneralCallIntClrW<'_, IntClrSpec> {
        GeneralCallIntClrW::new(self, 17)
    }
}
#[doc = "I2C_INT_CLR_REG\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`int_clr::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IntClrSpec;
impl crate::RegisterSpec for IntClrSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`int_clr::W`](W) writer structure"]
impl crate::Writable for IntClrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets INT_CLR to value 0"]
impl crate::Resettable for IntClrSpec {}
