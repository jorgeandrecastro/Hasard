#[doc = "Register `INT_ENA` reader"]
pub type R = crate::R<IntEnaSpec>;
#[doc = "Register `INT_ENA` writer"]
pub type W = crate::W<IntEnaSpec>;
#[doc = "Field `RX_START_INT_ENA` reader - a"]
pub type RxStartIntEnaR = crate::BitReader;
#[doc = "Field `RX_START_INT_ENA` writer - a"]
pub type RxStartIntEnaW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `TX_START_INT_ENA` reader - a"]
pub type TxStartIntEnaR = crate::BitReader;
#[doc = "Field `TX_START_INT_ENA` writer - a"]
pub type TxStartIntEnaW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RX_HUNG_INT_ENA` reader - a"]
pub type RxHungIntEnaR = crate::BitReader;
#[doc = "Field `RX_HUNG_INT_ENA` writer - a"]
pub type RxHungIntEnaW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `TX_HUNG_INT_ENA` reader - a"]
pub type TxHungIntEnaR = crate::BitReader;
#[doc = "Field `TX_HUNG_INT_ENA` writer - a"]
pub type TxHungIntEnaW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SEND_S_REG_Q_INT_ENA` reader - a"]
pub type SendSRegQIntEnaR = crate::BitReader;
#[doc = "Field `SEND_S_REG_Q_INT_ENA` writer - a"]
pub type SendSRegQIntEnaW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SEND_A_REG_Q_INT_ENA` reader - a"]
pub type SendARegQIntEnaR = crate::BitReader;
#[doc = "Field `SEND_A_REG_Q_INT_ENA` writer - a"]
pub type SendARegQIntEnaW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `OUTLINK_EOF_ERR_INT_ENA` reader - a"]
pub type OutlinkEofErrIntEnaR = crate::BitReader;
#[doc = "Field `OUTLINK_EOF_ERR_INT_ENA` writer - a"]
pub type OutlinkEofErrIntEnaW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `APP_CTRL0_INT_ENA` reader - a"]
pub type AppCtrl0IntEnaR = crate::BitReader;
#[doc = "Field `APP_CTRL0_INT_ENA` writer - a"]
pub type AppCtrl0IntEnaW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `APP_CTRL1_INT_ENA` reader - a"]
pub type AppCtrl1IntEnaR = crate::BitReader;
#[doc = "Field `APP_CTRL1_INT_ENA` writer - a"]
pub type AppCtrl1IntEnaW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - a"]
    #[inline(always)]
    pub fn rx_start_int_ena(&self) -> RxStartIntEnaR {
        RxStartIntEnaR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - a"]
    #[inline(always)]
    pub fn tx_start_int_ena(&self) -> TxStartIntEnaR {
        TxStartIntEnaR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - a"]
    #[inline(always)]
    pub fn rx_hung_int_ena(&self) -> RxHungIntEnaR {
        RxHungIntEnaR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - a"]
    #[inline(always)]
    pub fn tx_hung_int_ena(&self) -> TxHungIntEnaR {
        TxHungIntEnaR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - a"]
    #[inline(always)]
    pub fn send_s_reg_q_int_ena(&self) -> SendSRegQIntEnaR {
        SendSRegQIntEnaR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - a"]
    #[inline(always)]
    pub fn send_a_reg_q_int_ena(&self) -> SendARegQIntEnaR {
        SendARegQIntEnaR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - a"]
    #[inline(always)]
    pub fn outlink_eof_err_int_ena(&self) -> OutlinkEofErrIntEnaR {
        OutlinkEofErrIntEnaR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - a"]
    #[inline(always)]
    pub fn app_ctrl0_int_ena(&self) -> AppCtrl0IntEnaR {
        AppCtrl0IntEnaR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - a"]
    #[inline(always)]
    pub fn app_ctrl1_int_ena(&self) -> AppCtrl1IntEnaR {
        AppCtrl1IntEnaR::new(((self.bits >> 8) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - a"]
    #[inline(always)]
    pub fn rx_start_int_ena(&mut self) -> RxStartIntEnaW<'_, IntEnaSpec> {
        RxStartIntEnaW::new(self, 0)
    }
    #[doc = "Bit 1 - a"]
    #[inline(always)]
    pub fn tx_start_int_ena(&mut self) -> TxStartIntEnaW<'_, IntEnaSpec> {
        TxStartIntEnaW::new(self, 1)
    }
    #[doc = "Bit 2 - a"]
    #[inline(always)]
    pub fn rx_hung_int_ena(&mut self) -> RxHungIntEnaW<'_, IntEnaSpec> {
        RxHungIntEnaW::new(self, 2)
    }
    #[doc = "Bit 3 - a"]
    #[inline(always)]
    pub fn tx_hung_int_ena(&mut self) -> TxHungIntEnaW<'_, IntEnaSpec> {
        TxHungIntEnaW::new(self, 3)
    }
    #[doc = "Bit 4 - a"]
    #[inline(always)]
    pub fn send_s_reg_q_int_ena(&mut self) -> SendSRegQIntEnaW<'_, IntEnaSpec> {
        SendSRegQIntEnaW::new(self, 4)
    }
    #[doc = "Bit 5 - a"]
    #[inline(always)]
    pub fn send_a_reg_q_int_ena(&mut self) -> SendARegQIntEnaW<'_, IntEnaSpec> {
        SendARegQIntEnaW::new(self, 5)
    }
    #[doc = "Bit 6 - a"]
    #[inline(always)]
    pub fn outlink_eof_err_int_ena(&mut self) -> OutlinkEofErrIntEnaW<'_, IntEnaSpec> {
        OutlinkEofErrIntEnaW::new(self, 6)
    }
    #[doc = "Bit 7 - a"]
    #[inline(always)]
    pub fn app_ctrl0_int_ena(&mut self) -> AppCtrl0IntEnaW<'_, IntEnaSpec> {
        AppCtrl0IntEnaW::new(self, 7)
    }
    #[doc = "Bit 8 - a"]
    #[inline(always)]
    pub fn app_ctrl1_int_ena(&mut self) -> AppCtrl1IntEnaW<'_, IntEnaSpec> {
        AppCtrl1IntEnaW::new(self, 8)
    }
}
#[doc = "a\n\nYou can [`read`](crate::Reg::read) this register and get [`int_ena::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`int_ena::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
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
