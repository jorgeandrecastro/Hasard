#[doc = "Register `INT_CLR` writer"]
pub type W = crate::W<IntClrSpec>;
#[doc = "Field `RX_START_INT_CLR` writer - a"]
pub type RxStartIntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `TX_START_INT_CLR` writer - a"]
pub type TxStartIntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RX_HUNG_INT_CLR` writer - a"]
pub type RxHungIntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `TX_HUNG_INT_CLR` writer - a"]
pub type TxHungIntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SEND_S_REG_Q_INT_CLR` writer - a"]
pub type SendSRegQIntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SEND_A_REG_Q_INT_CLR` writer - a"]
pub type SendARegQIntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `OUTLINK_EOF_ERR_INT_CLR` writer - a"]
pub type OutlinkEofErrIntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `APP_CTRL0_INT_CLR` writer - a"]
pub type AppCtrl0IntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `APP_CTRL1_INT_CLR` writer - a"]
pub type AppCtrl1IntClrW<'a, REG> = crate::BitWriter<'a, REG>;
impl W {
    #[doc = "Bit 0 - a"]
    #[inline(always)]
    pub fn rx_start_int_clr(&mut self) -> RxStartIntClrW<'_, IntClrSpec> {
        RxStartIntClrW::new(self, 0)
    }
    #[doc = "Bit 1 - a"]
    #[inline(always)]
    pub fn tx_start_int_clr(&mut self) -> TxStartIntClrW<'_, IntClrSpec> {
        TxStartIntClrW::new(self, 1)
    }
    #[doc = "Bit 2 - a"]
    #[inline(always)]
    pub fn rx_hung_int_clr(&mut self) -> RxHungIntClrW<'_, IntClrSpec> {
        RxHungIntClrW::new(self, 2)
    }
    #[doc = "Bit 3 - a"]
    #[inline(always)]
    pub fn tx_hung_int_clr(&mut self) -> TxHungIntClrW<'_, IntClrSpec> {
        TxHungIntClrW::new(self, 3)
    }
    #[doc = "Bit 4 - a"]
    #[inline(always)]
    pub fn send_s_reg_q_int_clr(&mut self) -> SendSRegQIntClrW<'_, IntClrSpec> {
        SendSRegQIntClrW::new(self, 4)
    }
    #[doc = "Bit 5 - a"]
    #[inline(always)]
    pub fn send_a_reg_q_int_clr(&mut self) -> SendARegQIntClrW<'_, IntClrSpec> {
        SendARegQIntClrW::new(self, 5)
    }
    #[doc = "Bit 6 - a"]
    #[inline(always)]
    pub fn outlink_eof_err_int_clr(&mut self) -> OutlinkEofErrIntClrW<'_, IntClrSpec> {
        OutlinkEofErrIntClrW::new(self, 6)
    }
    #[doc = "Bit 7 - a"]
    #[inline(always)]
    pub fn app_ctrl0_int_clr(&mut self) -> AppCtrl0IntClrW<'_, IntClrSpec> {
        AppCtrl0IntClrW::new(self, 7)
    }
    #[doc = "Bit 8 - a"]
    #[inline(always)]
    pub fn app_ctrl1_int_clr(&mut self) -> AppCtrl1IntClrW<'_, IntClrSpec> {
        AppCtrl1IntClrW::new(self, 8)
    }
}
#[doc = "a\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`int_clr::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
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
