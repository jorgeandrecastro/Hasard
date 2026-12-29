#[doc = "Register `INT_RAW` reader"]
pub type R = crate::R<IntRawSpec>;
#[doc = "Register `INT_RAW` writer"]
pub type W = crate::W<IntRawSpec>;
#[doc = "Field `RX_START_INT_RAW` reader - a"]
pub type RxStartIntRawR = crate::BitReader;
#[doc = "Field `RX_START_INT_RAW` writer - a"]
pub type RxStartIntRawW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `TX_START_INT_RAW` reader - a"]
pub type TxStartIntRawR = crate::BitReader;
#[doc = "Field `TX_START_INT_RAW` writer - a"]
pub type TxStartIntRawW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RX_HUNG_INT_RAW` reader - a"]
pub type RxHungIntRawR = crate::BitReader;
#[doc = "Field `RX_HUNG_INT_RAW` writer - a"]
pub type RxHungIntRawW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `TX_HUNG_INT_RAW` reader - a"]
pub type TxHungIntRawR = crate::BitReader;
#[doc = "Field `TX_HUNG_INT_RAW` writer - a"]
pub type TxHungIntRawW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SEND_S_REG_Q_INT_RAW` reader - a"]
pub type SendSRegQIntRawR = crate::BitReader;
#[doc = "Field `SEND_S_REG_Q_INT_RAW` writer - a"]
pub type SendSRegQIntRawW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SEND_A_REG_Q_INT_RAW` reader - a"]
pub type SendARegQIntRawR = crate::BitReader;
#[doc = "Field `SEND_A_REG_Q_INT_RAW` writer - a"]
pub type SendARegQIntRawW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `OUT_EOF_INT_RAW` reader - This is the interrupt raw bit. Triggered when there are some errors in EOF in the"]
pub type OutEofIntRawR = crate::BitReader;
#[doc = "Field `OUT_EOF_INT_RAW` writer - This is the interrupt raw bit. Triggered when there are some errors in EOF in the"]
pub type OutEofIntRawW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `APP_CTRL0_INT_RAW` reader - Soft control int raw bit."]
pub type AppCtrl0IntRawR = crate::BitReader;
#[doc = "Field `APP_CTRL0_INT_RAW` writer - Soft control int raw bit."]
pub type AppCtrl0IntRawW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `APP_CTRL1_INT_RAW` reader - Soft control int raw bit."]
pub type AppCtrl1IntRawR = crate::BitReader;
#[doc = "Field `APP_CTRL1_INT_RAW` writer - Soft control int raw bit."]
pub type AppCtrl1IntRawW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - a"]
    #[inline(always)]
    pub fn rx_start_int_raw(&self) -> RxStartIntRawR {
        RxStartIntRawR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - a"]
    #[inline(always)]
    pub fn tx_start_int_raw(&self) -> TxStartIntRawR {
        TxStartIntRawR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - a"]
    #[inline(always)]
    pub fn rx_hung_int_raw(&self) -> RxHungIntRawR {
        RxHungIntRawR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - a"]
    #[inline(always)]
    pub fn tx_hung_int_raw(&self) -> TxHungIntRawR {
        TxHungIntRawR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - a"]
    #[inline(always)]
    pub fn send_s_reg_q_int_raw(&self) -> SendSRegQIntRawR {
        SendSRegQIntRawR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - a"]
    #[inline(always)]
    pub fn send_a_reg_q_int_raw(&self) -> SendARegQIntRawR {
        SendARegQIntRawR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - This is the interrupt raw bit. Triggered when there are some errors in EOF in the"]
    #[inline(always)]
    pub fn out_eof_int_raw(&self) -> OutEofIntRawR {
        OutEofIntRawR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Soft control int raw bit."]
    #[inline(always)]
    pub fn app_ctrl0_int_raw(&self) -> AppCtrl0IntRawR {
        AppCtrl0IntRawR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Soft control int raw bit."]
    #[inline(always)]
    pub fn app_ctrl1_int_raw(&self) -> AppCtrl1IntRawR {
        AppCtrl1IntRawR::new(((self.bits >> 8) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - a"]
    #[inline(always)]
    pub fn rx_start_int_raw(&mut self) -> RxStartIntRawW<'_, IntRawSpec> {
        RxStartIntRawW::new(self, 0)
    }
    #[doc = "Bit 1 - a"]
    #[inline(always)]
    pub fn tx_start_int_raw(&mut self) -> TxStartIntRawW<'_, IntRawSpec> {
        TxStartIntRawW::new(self, 1)
    }
    #[doc = "Bit 2 - a"]
    #[inline(always)]
    pub fn rx_hung_int_raw(&mut self) -> RxHungIntRawW<'_, IntRawSpec> {
        RxHungIntRawW::new(self, 2)
    }
    #[doc = "Bit 3 - a"]
    #[inline(always)]
    pub fn tx_hung_int_raw(&mut self) -> TxHungIntRawW<'_, IntRawSpec> {
        TxHungIntRawW::new(self, 3)
    }
    #[doc = "Bit 4 - a"]
    #[inline(always)]
    pub fn send_s_reg_q_int_raw(&mut self) -> SendSRegQIntRawW<'_, IntRawSpec> {
        SendSRegQIntRawW::new(self, 4)
    }
    #[doc = "Bit 5 - a"]
    #[inline(always)]
    pub fn send_a_reg_q_int_raw(&mut self) -> SendARegQIntRawW<'_, IntRawSpec> {
        SendARegQIntRawW::new(self, 5)
    }
    #[doc = "Bit 6 - This is the interrupt raw bit. Triggered when there are some errors in EOF in the"]
    #[inline(always)]
    pub fn out_eof_int_raw(&mut self) -> OutEofIntRawW<'_, IntRawSpec> {
        OutEofIntRawW::new(self, 6)
    }
    #[doc = "Bit 7 - Soft control int raw bit."]
    #[inline(always)]
    pub fn app_ctrl0_int_raw(&mut self) -> AppCtrl0IntRawW<'_, IntRawSpec> {
        AppCtrl0IntRawW::new(self, 7)
    }
    #[doc = "Bit 8 - Soft control int raw bit."]
    #[inline(always)]
    pub fn app_ctrl1_int_raw(&mut self) -> AppCtrl1IntRawW<'_, IntRawSpec> {
        AppCtrl1IntRawW::new(self, 8)
    }
}
#[doc = "a\n\nYou can [`read`](crate::Reg::read) this register and get [`int_raw::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`int_raw::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IntRawSpec;
impl crate::RegisterSpec for IntRawSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`int_raw::R`](R) reader structure"]
impl crate::Readable for IntRawSpec {}
#[doc = "`write(|w| ..)` method takes [`int_raw::W`](W) writer structure"]
impl crate::Writable for IntRawSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets INT_RAW to value 0"]
impl crate::Resettable for IntRawSpec {}
