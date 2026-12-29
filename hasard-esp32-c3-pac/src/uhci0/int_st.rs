#[doc = "Register `INT_ST` reader"]
pub type R = crate::R<IntStSpec>;
#[doc = "Field `RX_START_INT_ST` reader - a"]
pub type RxStartIntStR = crate::BitReader;
#[doc = "Field `TX_START_INT_ST` reader - a"]
pub type TxStartIntStR = crate::BitReader;
#[doc = "Field `RX_HUNG_INT_ST` reader - a"]
pub type RxHungIntStR = crate::BitReader;
#[doc = "Field `TX_HUNG_INT_ST` reader - a"]
pub type TxHungIntStR = crate::BitReader;
#[doc = "Field `SEND_S_REG_Q_INT_ST` reader - a"]
pub type SendSRegQIntStR = crate::BitReader;
#[doc = "Field `SEND_A_REG_Q_INT_ST` reader - a"]
pub type SendARegQIntStR = crate::BitReader;
#[doc = "Field `OUTLINK_EOF_ERR_INT_ST` reader - a"]
pub type OutlinkEofErrIntStR = crate::BitReader;
#[doc = "Field `APP_CTRL0_INT_ST` reader - a"]
pub type AppCtrl0IntStR = crate::BitReader;
#[doc = "Field `APP_CTRL1_INT_ST` reader - a"]
pub type AppCtrl1IntStR = crate::BitReader;
impl R {
    #[doc = "Bit 0 - a"]
    #[inline(always)]
    pub fn rx_start_int_st(&self) -> RxStartIntStR {
        RxStartIntStR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - a"]
    #[inline(always)]
    pub fn tx_start_int_st(&self) -> TxStartIntStR {
        TxStartIntStR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - a"]
    #[inline(always)]
    pub fn rx_hung_int_st(&self) -> RxHungIntStR {
        RxHungIntStR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - a"]
    #[inline(always)]
    pub fn tx_hung_int_st(&self) -> TxHungIntStR {
        TxHungIntStR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - a"]
    #[inline(always)]
    pub fn send_s_reg_q_int_st(&self) -> SendSRegQIntStR {
        SendSRegQIntStR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - a"]
    #[inline(always)]
    pub fn send_a_reg_q_int_st(&self) -> SendARegQIntStR {
        SendARegQIntStR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - a"]
    #[inline(always)]
    pub fn outlink_eof_err_int_st(&self) -> OutlinkEofErrIntStR {
        OutlinkEofErrIntStR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - a"]
    #[inline(always)]
    pub fn app_ctrl0_int_st(&self) -> AppCtrl0IntStR {
        AppCtrl0IntStR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - a"]
    #[inline(always)]
    pub fn app_ctrl1_int_st(&self) -> AppCtrl1IntStR {
        AppCtrl1IntStR::new(((self.bits >> 8) & 1) != 0)
    }
}
#[doc = "a\n\nYou can [`read`](crate::Reg::read) this register and get [`int_st::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IntStSpec;
impl crate::RegisterSpec for IntStSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`int_st::R`](R) reader structure"]
impl crate::Readable for IntStSpec {}
#[doc = "`reset()` method sets INT_ST to value 0"]
impl crate::Resettable for IntStSpec {}
