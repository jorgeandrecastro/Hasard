#[doc = "Register `INT_ENA` reader"]
pub type R = crate::R<IntEnaSpec>;
#[doc = "Register `INT_ENA` writer"]
pub type W = crate::W<IntEnaSpec>;
#[doc = "Field `RXFIFO_WM_INT_ENA` reader - reg_rxfifo_wm_int_ena"]
pub type RxfifoWmIntEnaR = crate::BitReader;
#[doc = "Field `RXFIFO_WM_INT_ENA` writer - reg_rxfifo_wm_int_ena"]
pub type RxfifoWmIntEnaW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `TXFIFO_WM_INT_ENA` reader - reg_txfifo_wm_int_ena"]
pub type TxfifoWmIntEnaR = crate::BitReader;
#[doc = "Field `TXFIFO_WM_INT_ENA` writer - reg_txfifo_wm_int_ena"]
pub type TxfifoWmIntEnaW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RXFIFO_OVF_INT_ENA` reader - reg_rxfifo_ovf_int_ena"]
pub type RxfifoOvfIntEnaR = crate::BitReader;
#[doc = "Field `RXFIFO_OVF_INT_ENA` writer - reg_rxfifo_ovf_int_ena"]
pub type RxfifoOvfIntEnaW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `END_DETECT_INT_ENA` reader - reg_end_detect_int_ena"]
pub type EndDetectIntEnaR = crate::BitReader;
#[doc = "Field `END_DETECT_INT_ENA` writer - reg_end_detect_int_ena"]
pub type EndDetectIntEnaW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `BYTE_TRANS_DONE_INT_ENA` reader - reg_byte_trans_done_int_ena"]
pub type ByteTransDoneIntEnaR = crate::BitReader;
#[doc = "Field `BYTE_TRANS_DONE_INT_ENA` writer - reg_byte_trans_done_int_ena"]
pub type ByteTransDoneIntEnaW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ARBITRATION_LOST_INT_ENA` reader - reg_arbitration_lost_int_ena"]
pub type ArbitrationLostIntEnaR = crate::BitReader;
#[doc = "Field `ARBITRATION_LOST_INT_ENA` writer - reg_arbitration_lost_int_ena"]
pub type ArbitrationLostIntEnaW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `MST_TXFIFO_UDF_INT_ENA` reader - reg_mst_txfifo_udf_int_ena"]
pub type MstTxfifoUdfIntEnaR = crate::BitReader;
#[doc = "Field `MST_TXFIFO_UDF_INT_ENA` writer - reg_mst_txfifo_udf_int_ena"]
pub type MstTxfifoUdfIntEnaW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `TRANS_COMPLETE_INT_ENA` reader - reg_trans_complete_int_ena"]
pub type TransCompleteIntEnaR = crate::BitReader;
#[doc = "Field `TRANS_COMPLETE_INT_ENA` writer - reg_trans_complete_int_ena"]
pub type TransCompleteIntEnaW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `TIME_OUT_INT_ENA` reader - reg_time_out_int_ena"]
pub type TimeOutIntEnaR = crate::BitReader;
#[doc = "Field `TIME_OUT_INT_ENA` writer - reg_time_out_int_ena"]
pub type TimeOutIntEnaW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `TRANS_START_INT_ENA` reader - reg_trans_start_int_ena"]
pub type TransStartIntEnaR = crate::BitReader;
#[doc = "Field `TRANS_START_INT_ENA` writer - reg_trans_start_int_ena"]
pub type TransStartIntEnaW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `NACK_INT_ENA` reader - reg_nack_int_ena"]
pub type NackIntEnaR = crate::BitReader;
#[doc = "Field `NACK_INT_ENA` writer - reg_nack_int_ena"]
pub type NackIntEnaW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `TXFIFO_OVF_INT_ENA` reader - reg_txfifo_ovf_int_ena"]
pub type TxfifoOvfIntEnaR = crate::BitReader;
#[doc = "Field `TXFIFO_OVF_INT_ENA` writer - reg_txfifo_ovf_int_ena"]
pub type TxfifoOvfIntEnaW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RXFIFO_UDF_INT_ENA` reader - reg_rxfifo_udf_int_ena"]
pub type RxfifoUdfIntEnaR = crate::BitReader;
#[doc = "Field `RXFIFO_UDF_INT_ENA` writer - reg_rxfifo_udf_int_ena"]
pub type RxfifoUdfIntEnaW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SCL_ST_TO_INT_ENA` reader - reg_scl_st_to_int_ena"]
pub type SclStToIntEnaR = crate::BitReader;
#[doc = "Field `SCL_ST_TO_INT_ENA` writer - reg_scl_st_to_int_ena"]
pub type SclStToIntEnaW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SCL_MAIN_ST_TO_INT_ENA` reader - reg_scl_main_st_to_int_ena"]
pub type SclMainStToIntEnaR = crate::BitReader;
#[doc = "Field `SCL_MAIN_ST_TO_INT_ENA` writer - reg_scl_main_st_to_int_ena"]
pub type SclMainStToIntEnaW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `DET_START_INT_ENA` reader - reg_det_start_int_ena"]
pub type DetStartIntEnaR = crate::BitReader;
#[doc = "Field `DET_START_INT_ENA` writer - reg_det_start_int_ena"]
pub type DetStartIntEnaW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SLAVE_STRETCH_INT_ENA` reader - reg_slave_stretch_int_ena"]
pub type SlaveStretchIntEnaR = crate::BitReader;
#[doc = "Field `SLAVE_STRETCH_INT_ENA` writer - reg_slave_stretch_int_ena"]
pub type SlaveStretchIntEnaW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `GENERAL_CALL_INT_ENA` reader - reg_general_call_int_ena"]
pub type GeneralCallIntEnaR = crate::BitReader;
#[doc = "Field `GENERAL_CALL_INT_ENA` writer - reg_general_call_int_ena"]
pub type GeneralCallIntEnaW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - reg_rxfifo_wm_int_ena"]
    #[inline(always)]
    pub fn rxfifo_wm_int_ena(&self) -> RxfifoWmIntEnaR {
        RxfifoWmIntEnaR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - reg_txfifo_wm_int_ena"]
    #[inline(always)]
    pub fn txfifo_wm_int_ena(&self) -> TxfifoWmIntEnaR {
        TxfifoWmIntEnaR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - reg_rxfifo_ovf_int_ena"]
    #[inline(always)]
    pub fn rxfifo_ovf_int_ena(&self) -> RxfifoOvfIntEnaR {
        RxfifoOvfIntEnaR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - reg_end_detect_int_ena"]
    #[inline(always)]
    pub fn end_detect_int_ena(&self) -> EndDetectIntEnaR {
        EndDetectIntEnaR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - reg_byte_trans_done_int_ena"]
    #[inline(always)]
    pub fn byte_trans_done_int_ena(&self) -> ByteTransDoneIntEnaR {
        ByteTransDoneIntEnaR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - reg_arbitration_lost_int_ena"]
    #[inline(always)]
    pub fn arbitration_lost_int_ena(&self) -> ArbitrationLostIntEnaR {
        ArbitrationLostIntEnaR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - reg_mst_txfifo_udf_int_ena"]
    #[inline(always)]
    pub fn mst_txfifo_udf_int_ena(&self) -> MstTxfifoUdfIntEnaR {
        MstTxfifoUdfIntEnaR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - reg_trans_complete_int_ena"]
    #[inline(always)]
    pub fn trans_complete_int_ena(&self) -> TransCompleteIntEnaR {
        TransCompleteIntEnaR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - reg_time_out_int_ena"]
    #[inline(always)]
    pub fn time_out_int_ena(&self) -> TimeOutIntEnaR {
        TimeOutIntEnaR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - reg_trans_start_int_ena"]
    #[inline(always)]
    pub fn trans_start_int_ena(&self) -> TransStartIntEnaR {
        TransStartIntEnaR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - reg_nack_int_ena"]
    #[inline(always)]
    pub fn nack_int_ena(&self) -> NackIntEnaR {
        NackIntEnaR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - reg_txfifo_ovf_int_ena"]
    #[inline(always)]
    pub fn txfifo_ovf_int_ena(&self) -> TxfifoOvfIntEnaR {
        TxfifoOvfIntEnaR::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - reg_rxfifo_udf_int_ena"]
    #[inline(always)]
    pub fn rxfifo_udf_int_ena(&self) -> RxfifoUdfIntEnaR {
        RxfifoUdfIntEnaR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - reg_scl_st_to_int_ena"]
    #[inline(always)]
    pub fn scl_st_to_int_ena(&self) -> SclStToIntEnaR {
        SclStToIntEnaR::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - reg_scl_main_st_to_int_ena"]
    #[inline(always)]
    pub fn scl_main_st_to_int_ena(&self) -> SclMainStToIntEnaR {
        SclMainStToIntEnaR::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - reg_det_start_int_ena"]
    #[inline(always)]
    pub fn det_start_int_ena(&self) -> DetStartIntEnaR {
        DetStartIntEnaR::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - reg_slave_stretch_int_ena"]
    #[inline(always)]
    pub fn slave_stretch_int_ena(&self) -> SlaveStretchIntEnaR {
        SlaveStretchIntEnaR::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - reg_general_call_int_ena"]
    #[inline(always)]
    pub fn general_call_int_ena(&self) -> GeneralCallIntEnaR {
        GeneralCallIntEnaR::new(((self.bits >> 17) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - reg_rxfifo_wm_int_ena"]
    #[inline(always)]
    pub fn rxfifo_wm_int_ena(&mut self) -> RxfifoWmIntEnaW<'_, IntEnaSpec> {
        RxfifoWmIntEnaW::new(self, 0)
    }
    #[doc = "Bit 1 - reg_txfifo_wm_int_ena"]
    #[inline(always)]
    pub fn txfifo_wm_int_ena(&mut self) -> TxfifoWmIntEnaW<'_, IntEnaSpec> {
        TxfifoWmIntEnaW::new(self, 1)
    }
    #[doc = "Bit 2 - reg_rxfifo_ovf_int_ena"]
    #[inline(always)]
    pub fn rxfifo_ovf_int_ena(&mut self) -> RxfifoOvfIntEnaW<'_, IntEnaSpec> {
        RxfifoOvfIntEnaW::new(self, 2)
    }
    #[doc = "Bit 3 - reg_end_detect_int_ena"]
    #[inline(always)]
    pub fn end_detect_int_ena(&mut self) -> EndDetectIntEnaW<'_, IntEnaSpec> {
        EndDetectIntEnaW::new(self, 3)
    }
    #[doc = "Bit 4 - reg_byte_trans_done_int_ena"]
    #[inline(always)]
    pub fn byte_trans_done_int_ena(&mut self) -> ByteTransDoneIntEnaW<'_, IntEnaSpec> {
        ByteTransDoneIntEnaW::new(self, 4)
    }
    #[doc = "Bit 5 - reg_arbitration_lost_int_ena"]
    #[inline(always)]
    pub fn arbitration_lost_int_ena(&mut self) -> ArbitrationLostIntEnaW<'_, IntEnaSpec> {
        ArbitrationLostIntEnaW::new(self, 5)
    }
    #[doc = "Bit 6 - reg_mst_txfifo_udf_int_ena"]
    #[inline(always)]
    pub fn mst_txfifo_udf_int_ena(&mut self) -> MstTxfifoUdfIntEnaW<'_, IntEnaSpec> {
        MstTxfifoUdfIntEnaW::new(self, 6)
    }
    #[doc = "Bit 7 - reg_trans_complete_int_ena"]
    #[inline(always)]
    pub fn trans_complete_int_ena(&mut self) -> TransCompleteIntEnaW<'_, IntEnaSpec> {
        TransCompleteIntEnaW::new(self, 7)
    }
    #[doc = "Bit 8 - reg_time_out_int_ena"]
    #[inline(always)]
    pub fn time_out_int_ena(&mut self) -> TimeOutIntEnaW<'_, IntEnaSpec> {
        TimeOutIntEnaW::new(self, 8)
    }
    #[doc = "Bit 9 - reg_trans_start_int_ena"]
    #[inline(always)]
    pub fn trans_start_int_ena(&mut self) -> TransStartIntEnaW<'_, IntEnaSpec> {
        TransStartIntEnaW::new(self, 9)
    }
    #[doc = "Bit 10 - reg_nack_int_ena"]
    #[inline(always)]
    pub fn nack_int_ena(&mut self) -> NackIntEnaW<'_, IntEnaSpec> {
        NackIntEnaW::new(self, 10)
    }
    #[doc = "Bit 11 - reg_txfifo_ovf_int_ena"]
    #[inline(always)]
    pub fn txfifo_ovf_int_ena(&mut self) -> TxfifoOvfIntEnaW<'_, IntEnaSpec> {
        TxfifoOvfIntEnaW::new(self, 11)
    }
    #[doc = "Bit 12 - reg_rxfifo_udf_int_ena"]
    #[inline(always)]
    pub fn rxfifo_udf_int_ena(&mut self) -> RxfifoUdfIntEnaW<'_, IntEnaSpec> {
        RxfifoUdfIntEnaW::new(self, 12)
    }
    #[doc = "Bit 13 - reg_scl_st_to_int_ena"]
    #[inline(always)]
    pub fn scl_st_to_int_ena(&mut self) -> SclStToIntEnaW<'_, IntEnaSpec> {
        SclStToIntEnaW::new(self, 13)
    }
    #[doc = "Bit 14 - reg_scl_main_st_to_int_ena"]
    #[inline(always)]
    pub fn scl_main_st_to_int_ena(&mut self) -> SclMainStToIntEnaW<'_, IntEnaSpec> {
        SclMainStToIntEnaW::new(self, 14)
    }
    #[doc = "Bit 15 - reg_det_start_int_ena"]
    #[inline(always)]
    pub fn det_start_int_ena(&mut self) -> DetStartIntEnaW<'_, IntEnaSpec> {
        DetStartIntEnaW::new(self, 15)
    }
    #[doc = "Bit 16 - reg_slave_stretch_int_ena"]
    #[inline(always)]
    pub fn slave_stretch_int_ena(&mut self) -> SlaveStretchIntEnaW<'_, IntEnaSpec> {
        SlaveStretchIntEnaW::new(self, 16)
    }
    #[doc = "Bit 17 - reg_general_call_int_ena"]
    #[inline(always)]
    pub fn general_call_int_ena(&mut self) -> GeneralCallIntEnaW<'_, IntEnaSpec> {
        GeneralCallIntEnaW::new(self, 17)
    }
}
#[doc = "I2C_INT_ENA_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`int_ena::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`int_ena::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IntEnaSpec;
impl crate::RegisterSpec for IntEnaSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`int_ena::R`](R) reader structure"]
impl crate::Readable for IntEnaSpec {}
#[doc = "`write(|w| ..)` method takes [`int_ena::W`](W) writer structure"]
impl crate::Writable for IntEnaSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets INT_ENA to value 0"]
impl crate::Resettable for IntEnaSpec {}
