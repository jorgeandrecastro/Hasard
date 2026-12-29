#[doc = "Register `CTR` reader"]
pub type R = crate::R<CtrSpec>;
#[doc = "Register `CTR` writer"]
pub type W = crate::W<CtrSpec>;
#[doc = "Field `SDA_FORCE_OUT` reader - reg_sda_force_out"]
pub type SdaForceOutR = crate::BitReader;
#[doc = "Field `SDA_FORCE_OUT` writer - reg_sda_force_out"]
pub type SdaForceOutW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SCL_FORCE_OUT` reader - reg_scl_force_out"]
pub type SclForceOutR = crate::BitReader;
#[doc = "Field `SCL_FORCE_OUT` writer - reg_scl_force_out"]
pub type SclForceOutW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SAMPLE_SCL_LEVEL` reader - reg_sample_scl_level"]
pub type SampleSclLevelR = crate::BitReader;
#[doc = "Field `SAMPLE_SCL_LEVEL` writer - reg_sample_scl_level"]
pub type SampleSclLevelW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RX_FULL_ACK_LEVEL` reader - reg_rx_full_ack_level"]
pub type RxFullAckLevelR = crate::BitReader;
#[doc = "Field `RX_FULL_ACK_LEVEL` writer - reg_rx_full_ack_level"]
pub type RxFullAckLevelW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `MS_MODE` reader - reg_ms_mode"]
pub type MsModeR = crate::BitReader;
#[doc = "Field `MS_MODE` writer - reg_ms_mode"]
pub type MsModeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `TRANS_START` writer - reg_trans_start"]
pub type TransStartW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `TX_LSB_FIRST` reader - reg_tx_lsb_first"]
pub type TxLsbFirstR = crate::BitReader;
#[doc = "Field `TX_LSB_FIRST` writer - reg_tx_lsb_first"]
pub type TxLsbFirstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RX_LSB_FIRST` reader - reg_rx_lsb_first"]
pub type RxLsbFirstR = crate::BitReader;
#[doc = "Field `RX_LSB_FIRST` writer - reg_rx_lsb_first"]
pub type RxLsbFirstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CLK_EN` reader - reg_clk_en"]
pub type ClkEnR = crate::BitReader;
#[doc = "Field `CLK_EN` writer - reg_clk_en"]
pub type ClkEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ARBITRATION_EN` reader - reg_arbitration_en"]
pub type ArbitrationEnR = crate::BitReader;
#[doc = "Field `ARBITRATION_EN` writer - reg_arbitration_en"]
pub type ArbitrationEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FSM_RST` writer - reg_fsm_rst"]
pub type FsmRstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CONF_UPGATE` writer - reg_conf_upgate"]
pub type ConfUpgateW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SLV_TX_AUTO_START_EN` reader - reg_slv_tx_auto_start_en"]
pub type SlvTxAutoStartEnR = crate::BitReader;
#[doc = "Field `SLV_TX_AUTO_START_EN` writer - reg_slv_tx_auto_start_en"]
pub type SlvTxAutoStartEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ADDR_10BIT_RW_CHECK_EN` reader - reg_addr_10bit_rw_check_en"]
pub type Addr10bitRwCheckEnR = crate::BitReader;
#[doc = "Field `ADDR_10BIT_RW_CHECK_EN` writer - reg_addr_10bit_rw_check_en"]
pub type Addr10bitRwCheckEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ADDR_BROADCASTING_EN` reader - reg_addr_broadcasting_en"]
pub type AddrBroadcastingEnR = crate::BitReader;
#[doc = "Field `ADDR_BROADCASTING_EN` writer - reg_addr_broadcasting_en"]
pub type AddrBroadcastingEnW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - reg_sda_force_out"]
    #[inline(always)]
    pub fn sda_force_out(&self) -> SdaForceOutR {
        SdaForceOutR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - reg_scl_force_out"]
    #[inline(always)]
    pub fn scl_force_out(&self) -> SclForceOutR {
        SclForceOutR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - reg_sample_scl_level"]
    #[inline(always)]
    pub fn sample_scl_level(&self) -> SampleSclLevelR {
        SampleSclLevelR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - reg_rx_full_ack_level"]
    #[inline(always)]
    pub fn rx_full_ack_level(&self) -> RxFullAckLevelR {
        RxFullAckLevelR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - reg_ms_mode"]
    #[inline(always)]
    pub fn ms_mode(&self) -> MsModeR {
        MsModeR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 6 - reg_tx_lsb_first"]
    #[inline(always)]
    pub fn tx_lsb_first(&self) -> TxLsbFirstR {
        TxLsbFirstR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - reg_rx_lsb_first"]
    #[inline(always)]
    pub fn rx_lsb_first(&self) -> RxLsbFirstR {
        RxLsbFirstR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - reg_clk_en"]
    #[inline(always)]
    pub fn clk_en(&self) -> ClkEnR {
        ClkEnR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - reg_arbitration_en"]
    #[inline(always)]
    pub fn arbitration_en(&self) -> ArbitrationEnR {
        ArbitrationEnR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 12 - reg_slv_tx_auto_start_en"]
    #[inline(always)]
    pub fn slv_tx_auto_start_en(&self) -> SlvTxAutoStartEnR {
        SlvTxAutoStartEnR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - reg_addr_10bit_rw_check_en"]
    #[inline(always)]
    pub fn addr_10bit_rw_check_en(&self) -> Addr10bitRwCheckEnR {
        Addr10bitRwCheckEnR::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - reg_addr_broadcasting_en"]
    #[inline(always)]
    pub fn addr_broadcasting_en(&self) -> AddrBroadcastingEnR {
        AddrBroadcastingEnR::new(((self.bits >> 14) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - reg_sda_force_out"]
    #[inline(always)]
    pub fn sda_force_out(&mut self) -> SdaForceOutW<'_, CtrSpec> {
        SdaForceOutW::new(self, 0)
    }
    #[doc = "Bit 1 - reg_scl_force_out"]
    #[inline(always)]
    pub fn scl_force_out(&mut self) -> SclForceOutW<'_, CtrSpec> {
        SclForceOutW::new(self, 1)
    }
    #[doc = "Bit 2 - reg_sample_scl_level"]
    #[inline(always)]
    pub fn sample_scl_level(&mut self) -> SampleSclLevelW<'_, CtrSpec> {
        SampleSclLevelW::new(self, 2)
    }
    #[doc = "Bit 3 - reg_rx_full_ack_level"]
    #[inline(always)]
    pub fn rx_full_ack_level(&mut self) -> RxFullAckLevelW<'_, CtrSpec> {
        RxFullAckLevelW::new(self, 3)
    }
    #[doc = "Bit 4 - reg_ms_mode"]
    #[inline(always)]
    pub fn ms_mode(&mut self) -> MsModeW<'_, CtrSpec> {
        MsModeW::new(self, 4)
    }
    #[doc = "Bit 5 - reg_trans_start"]
    #[inline(always)]
    pub fn trans_start(&mut self) -> TransStartW<'_, CtrSpec> {
        TransStartW::new(self, 5)
    }
    #[doc = "Bit 6 - reg_tx_lsb_first"]
    #[inline(always)]
    pub fn tx_lsb_first(&mut self) -> TxLsbFirstW<'_, CtrSpec> {
        TxLsbFirstW::new(self, 6)
    }
    #[doc = "Bit 7 - reg_rx_lsb_first"]
    #[inline(always)]
    pub fn rx_lsb_first(&mut self) -> RxLsbFirstW<'_, CtrSpec> {
        RxLsbFirstW::new(self, 7)
    }
    #[doc = "Bit 8 - reg_clk_en"]
    #[inline(always)]
    pub fn clk_en(&mut self) -> ClkEnW<'_, CtrSpec> {
        ClkEnW::new(self, 8)
    }
    #[doc = "Bit 9 - reg_arbitration_en"]
    #[inline(always)]
    pub fn arbitration_en(&mut self) -> ArbitrationEnW<'_, CtrSpec> {
        ArbitrationEnW::new(self, 9)
    }
    #[doc = "Bit 10 - reg_fsm_rst"]
    #[inline(always)]
    pub fn fsm_rst(&mut self) -> FsmRstW<'_, CtrSpec> {
        FsmRstW::new(self, 10)
    }
    #[doc = "Bit 11 - reg_conf_upgate"]
    #[inline(always)]
    pub fn conf_upgate(&mut self) -> ConfUpgateW<'_, CtrSpec> {
        ConfUpgateW::new(self, 11)
    }
    #[doc = "Bit 12 - reg_slv_tx_auto_start_en"]
    #[inline(always)]
    pub fn slv_tx_auto_start_en(&mut self) -> SlvTxAutoStartEnW<'_, CtrSpec> {
        SlvTxAutoStartEnW::new(self, 12)
    }
    #[doc = "Bit 13 - reg_addr_10bit_rw_check_en"]
    #[inline(always)]
    pub fn addr_10bit_rw_check_en(&mut self) -> Addr10bitRwCheckEnW<'_, CtrSpec> {
        Addr10bitRwCheckEnW::new(self, 13)
    }
    #[doc = "Bit 14 - reg_addr_broadcasting_en"]
    #[inline(always)]
    pub fn addr_broadcasting_en(&mut self) -> AddrBroadcastingEnW<'_, CtrSpec> {
        AddrBroadcastingEnW::new(self, 14)
    }
}
#[doc = "I2C_CTR_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`ctr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CtrSpec;
impl crate::RegisterSpec for CtrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ctr::R`](R) reader structure"]
impl crate::Readable for CtrSpec {}
#[doc = "`write(|w| ..)` method takes [`ctr::W`](W) writer structure"]
impl crate::Writable for CtrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CTR to value 0x020b"]
impl crate::Resettable for CtrSpec {
    const RESET_VALUE: u32 = 0x020b;
}
