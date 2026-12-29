#[doc = "Register `INT_CLR` writer"]
pub type W = crate::W<IntClrSpec>;
#[doc = "Field `CH_TX_END(0-1)` writer - reg_ch%s_tx_end_int_clr."]
pub type ChTxEndW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CH_RX_END(2-3)` writer - reg_ch2_rx_end_int_clr."]
pub type ChRxEndW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CH_TX_ERR(0-1)` writer - reg_ch%s_err_int_clr."]
pub type ChTxErrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CH_RX_ERR(2-3)` writer - reg_ch2_err_int_clr."]
pub type ChRxErrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CH_TX_THR_EVENT(0-1)` writer - reg_ch%s_tx_thr_event_int_clr."]
pub type ChTxThrEventW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CH_RX_THR_EVENT(2-3)` writer - reg_ch2_rx_thr_event_int_clr."]
pub type ChRxThrEventW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CH_TX_LOOP(0-1)` writer - reg_ch%s_tx_loop_int_clr."]
pub type ChTxLoopW<'a, REG> = crate::BitWriter<'a, REG>;
impl W {
    #[doc = "reg_ch(0-1)_tx_end_int_clr."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `CH0_TX_END` field.</div>"]
    #[inline(always)]
    pub fn ch_tx_end(&mut self, n: u8) -> ChTxEndW<'_, IntClrSpec> {
        #[allow(clippy::no_effect)]
        [(); 2][n as usize];
        ChTxEndW::new(self, n)
    }
    #[doc = "Bit 0 - reg_ch0_tx_end_int_clr."]
    #[inline(always)]
    pub fn ch0_tx_end(&mut self) -> ChTxEndW<'_, IntClrSpec> {
        ChTxEndW::new(self, 0)
    }
    #[doc = "Bit 1 - reg_ch1_tx_end_int_clr."]
    #[inline(always)]
    pub fn ch1_tx_end(&mut self) -> ChTxEndW<'_, IntClrSpec> {
        ChTxEndW::new(self, 1)
    }
    #[doc = "reg_ch2_rx_end_int_clr."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `CH2_RX_END` field.</div>"]
    #[inline(always)]
    pub fn ch_rx_end(&mut self, n: u8) -> ChRxEndW<'_, IntClrSpec> {
        #[allow(clippy::no_effect)]
        [(); 2][n as usize];
        ChRxEndW::new(self, n + 2)
    }
    #[doc = "Bit 2 - reg_ch2_rx_end_int_clr."]
    #[inline(always)]
    pub fn ch2_rx_end(&mut self) -> ChRxEndW<'_, IntClrSpec> {
        ChRxEndW::new(self, 2)
    }
    #[doc = "Bit 3 - reg_ch2_rx_end_int_clr."]
    #[inline(always)]
    pub fn ch3_rx_end(&mut self) -> ChRxEndW<'_, IntClrSpec> {
        ChRxEndW::new(self, 3)
    }
    #[doc = "reg_ch(0-1)_err_int_clr."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `CH0_TX_ERR` field.</div>"]
    #[inline(always)]
    pub fn ch_tx_err(&mut self, n: u8) -> ChTxErrW<'_, IntClrSpec> {
        #[allow(clippy::no_effect)]
        [(); 2][n as usize];
        ChTxErrW::new(self, n + 4)
    }
    #[doc = "Bit 4 - reg_ch0_err_int_clr."]
    #[inline(always)]
    pub fn ch0_tx_err(&mut self) -> ChTxErrW<'_, IntClrSpec> {
        ChTxErrW::new(self, 4)
    }
    #[doc = "Bit 5 - reg_ch1_err_int_clr."]
    #[inline(always)]
    pub fn ch1_tx_err(&mut self) -> ChTxErrW<'_, IntClrSpec> {
        ChTxErrW::new(self, 5)
    }
    #[doc = "reg_ch2_err_int_clr."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `CH2_RX_ERR` field.</div>"]
    #[inline(always)]
    pub fn ch_rx_err(&mut self, n: u8) -> ChRxErrW<'_, IntClrSpec> {
        #[allow(clippy::no_effect)]
        [(); 2][n as usize];
        ChRxErrW::new(self, n + 6)
    }
    #[doc = "Bit 6 - reg_ch2_err_int_clr."]
    #[inline(always)]
    pub fn ch2_rx_err(&mut self) -> ChRxErrW<'_, IntClrSpec> {
        ChRxErrW::new(self, 6)
    }
    #[doc = "Bit 7 - reg_ch2_err_int_clr."]
    #[inline(always)]
    pub fn ch3_rx_err(&mut self) -> ChRxErrW<'_, IntClrSpec> {
        ChRxErrW::new(self, 7)
    }
    #[doc = "reg_ch(0-1)_tx_thr_event_int_clr."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `CH0_TX_THR_EVENT` field.</div>"]
    #[inline(always)]
    pub fn ch_tx_thr_event(&mut self, n: u8) -> ChTxThrEventW<'_, IntClrSpec> {
        #[allow(clippy::no_effect)]
        [(); 2][n as usize];
        ChTxThrEventW::new(self, n + 8)
    }
    #[doc = "Bit 8 - reg_ch0_tx_thr_event_int_clr."]
    #[inline(always)]
    pub fn ch0_tx_thr_event(&mut self) -> ChTxThrEventW<'_, IntClrSpec> {
        ChTxThrEventW::new(self, 8)
    }
    #[doc = "Bit 9 - reg_ch1_tx_thr_event_int_clr."]
    #[inline(always)]
    pub fn ch1_tx_thr_event(&mut self) -> ChTxThrEventW<'_, IntClrSpec> {
        ChTxThrEventW::new(self, 9)
    }
    #[doc = "reg_ch2_rx_thr_event_int_clr."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `CH2_RX_THR_EVENT` field.</div>"]
    #[inline(always)]
    pub fn ch_rx_thr_event(&mut self, n: u8) -> ChRxThrEventW<'_, IntClrSpec> {
        #[allow(clippy::no_effect)]
        [(); 2][n as usize];
        ChRxThrEventW::new(self, n + 10)
    }
    #[doc = "Bit 10 - reg_ch2_rx_thr_event_int_clr."]
    #[inline(always)]
    pub fn ch2_rx_thr_event(&mut self) -> ChRxThrEventW<'_, IntClrSpec> {
        ChRxThrEventW::new(self, 10)
    }
    #[doc = "Bit 11 - reg_ch2_rx_thr_event_int_clr."]
    #[inline(always)]
    pub fn ch3_rx_thr_event(&mut self) -> ChRxThrEventW<'_, IntClrSpec> {
        ChRxThrEventW::new(self, 11)
    }
    #[doc = "reg_ch(0-1)_tx_loop_int_clr."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `CH0_TX_LOOP` field.</div>"]
    #[inline(always)]
    pub fn ch_tx_loop(&mut self, n: u8) -> ChTxLoopW<'_, IntClrSpec> {
        #[allow(clippy::no_effect)]
        [(); 2][n as usize];
        ChTxLoopW::new(self, n + 12)
    }
    #[doc = "Bit 12 - reg_ch0_tx_loop_int_clr."]
    #[inline(always)]
    pub fn ch0_tx_loop(&mut self) -> ChTxLoopW<'_, IntClrSpec> {
        ChTxLoopW::new(self, 12)
    }
    #[doc = "Bit 13 - reg_ch1_tx_loop_int_clr."]
    #[inline(always)]
    pub fn ch1_tx_loop(&mut self) -> ChTxLoopW<'_, IntClrSpec> {
        ChTxLoopW::new(self, 13)
    }
}
#[doc = "RMT_INT_CLR_REG.\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`int_clr::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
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
