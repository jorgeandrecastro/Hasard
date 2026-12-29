#[doc = "Register `SR` reader"]
pub type R = crate::R<SrSpec>;
#[doc = "Field `RESP_REC` reader - reg_resp_rec"]
pub type RespRecR = crate::BitReader;
#[doc = "Field `SLAVE_RW` reader - reg_slave_rw"]
pub type SlaveRwR = crate::BitReader;
#[doc = "Field `ARB_LOST` reader - reg_arb_lost"]
pub type ArbLostR = crate::BitReader;
#[doc = "Field `BUS_BUSY` reader - reg_bus_busy"]
pub type BusBusyR = crate::BitReader;
#[doc = "Field `SLAVE_ADDRESSED` reader - reg_slave_addressed"]
pub type SlaveAddressedR = crate::BitReader;
#[doc = "Field `RXFIFO_CNT` reader - reg_rxfifo_cnt"]
pub type RxfifoCntR = crate::FieldReader;
#[doc = "Field `STRETCH_CAUSE` reader - reg_stretch_cause"]
pub type StretchCauseR = crate::FieldReader;
#[doc = "Field `TXFIFO_CNT` reader - reg_txfifo_cnt"]
pub type TxfifoCntR = crate::FieldReader;
#[doc = "Field `SCL_MAIN_STATE_LAST` reader - reg_scl_main_state_last"]
pub type SclMainStateLastR = crate::FieldReader;
#[doc = "Field `SCL_STATE_LAST` reader - reg_scl_state_last"]
pub type SclStateLastR = crate::FieldReader;
impl R {
    #[doc = "Bit 0 - reg_resp_rec"]
    #[inline(always)]
    pub fn resp_rec(&self) -> RespRecR {
        RespRecR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - reg_slave_rw"]
    #[inline(always)]
    pub fn slave_rw(&self) -> SlaveRwR {
        SlaveRwR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 3 - reg_arb_lost"]
    #[inline(always)]
    pub fn arb_lost(&self) -> ArbLostR {
        ArbLostR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - reg_bus_busy"]
    #[inline(always)]
    pub fn bus_busy(&self) -> BusBusyR {
        BusBusyR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - reg_slave_addressed"]
    #[inline(always)]
    pub fn slave_addressed(&self) -> SlaveAddressedR {
        SlaveAddressedR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bits 8:13 - reg_rxfifo_cnt"]
    #[inline(always)]
    pub fn rxfifo_cnt(&self) -> RxfifoCntR {
        RxfifoCntR::new(((self.bits >> 8) & 0x3f) as u8)
    }
    #[doc = "Bits 14:15 - reg_stretch_cause"]
    #[inline(always)]
    pub fn stretch_cause(&self) -> StretchCauseR {
        StretchCauseR::new(((self.bits >> 14) & 3) as u8)
    }
    #[doc = "Bits 18:23 - reg_txfifo_cnt"]
    #[inline(always)]
    pub fn txfifo_cnt(&self) -> TxfifoCntR {
        TxfifoCntR::new(((self.bits >> 18) & 0x3f) as u8)
    }
    #[doc = "Bits 24:26 - reg_scl_main_state_last"]
    #[inline(always)]
    pub fn scl_main_state_last(&self) -> SclMainStateLastR {
        SclMainStateLastR::new(((self.bits >> 24) & 7) as u8)
    }
    #[doc = "Bits 28:30 - reg_scl_state_last"]
    #[inline(always)]
    pub fn scl_state_last(&self) -> SclStateLastR {
        SclStateLastR::new(((self.bits >> 28) & 7) as u8)
    }
}
#[doc = "I2C_SR_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`sr::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SrSpec;
impl crate::RegisterSpec for SrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`sr::R`](R) reader structure"]
impl crate::Readable for SrSpec {}
#[doc = "`reset()` method sets SR to value 0xc000"]
impl crate::Resettable for SrSpec {
    const RESET_VALUE: u32 = 0xc000;
}
