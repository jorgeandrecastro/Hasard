#[doc = "Register `INT_RAW` reader"]
pub type R = crate::R<IntRawSpec>;
#[doc = "Register `INT_RAW` writer"]
pub type W = crate::W<IntRawSpec>;
#[doc = "Field `CH_TX_END(0-1)` reader - reg_ch%s_tx_end_int_raw."]
pub type ChTxEndR = crate::BitReader;
#[doc = "Field `CH_TX_END(0-1)` writer - reg_ch%s_tx_end_int_raw."]
pub type ChTxEndW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CH_RX_END(2-3)` reader - reg_ch2_rx_end_int_raw."]
pub type ChRxEndR = crate::BitReader;
#[doc = "Field `CH_RX_END(2-3)` writer - reg_ch2_rx_end_int_raw."]
pub type ChRxEndW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CH_TX_ERR(0-1)` reader - reg_ch%s_err_int_raw."]
pub type ChTxErrR = crate::BitReader;
#[doc = "Field `CH_TX_ERR(0-1)` writer - reg_ch%s_err_int_raw."]
pub type ChTxErrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CH_RX_ERR(2-3)` reader - reg_ch2_err_int_raw."]
pub type ChRxErrR = crate::BitReader;
#[doc = "Field `CH_RX_ERR(2-3)` writer - reg_ch2_err_int_raw."]
pub type ChRxErrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CH_TX_THR_EVENT(0-1)` reader - reg_ch%s_tx_thr_event_int_raw."]
pub type ChTxThrEventR = crate::BitReader;
#[doc = "Field `CH_TX_THR_EVENT(0-1)` writer - reg_ch%s_tx_thr_event_int_raw."]
pub type ChTxThrEventW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CH_RX_THR_EVENT(2-3)` reader - reg_ch2_rx_thr_event_int_raw."]
pub type ChRxThrEventR = crate::BitReader;
#[doc = "Field `CH_RX_THR_EVENT(2-3)` writer - reg_ch2_rx_thr_event_int_raw."]
pub type ChRxThrEventW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CH_TX_LOOP(0-1)` reader - reg_ch%s_tx_loop_int_raw."]
pub type ChTxLoopR = crate::BitReader;
#[doc = "Field `CH_TX_LOOP(0-1)` writer - reg_ch%s_tx_loop_int_raw."]
pub type ChTxLoopW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "reg_ch(0-1)_tx_end_int_raw."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `CH0_TX_END` field.</div>"]
    #[inline(always)]
    pub fn ch_tx_end(&self, n: u8) -> ChTxEndR {
        #[allow(clippy::no_effect)]
        [(); 2][n as usize];
        ChTxEndR::new(((self.bits >> n) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "reg_ch(0-1)_tx_end_int_raw."]
    #[inline(always)]
    pub fn ch_tx_end_iter(&self) -> impl Iterator<Item = ChTxEndR> + '_ {
        (0..2).map(move |n| ChTxEndR::new(((self.bits >> n) & 1) != 0))
    }
    #[doc = "Bit 0 - reg_ch0_tx_end_int_raw."]
    #[inline(always)]
    pub fn ch0_tx_end(&self) -> ChTxEndR {
        ChTxEndR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - reg_ch1_tx_end_int_raw."]
    #[inline(always)]
    pub fn ch1_tx_end(&self) -> ChTxEndR {
        ChTxEndR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "reg_ch2_rx_end_int_raw."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `CH2_RX_END` field.</div>"]
    #[inline(always)]
    pub fn ch_rx_end(&self, n: u8) -> ChRxEndR {
        #[allow(clippy::no_effect)]
        [(); 2][n as usize];
        ChRxEndR::new(((self.bits >> (n + 2)) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "reg_ch2_rx_end_int_raw."]
    #[inline(always)]
    pub fn ch_rx_end_iter(&self) -> impl Iterator<Item = ChRxEndR> + '_ {
        (0..2).map(move |n| ChRxEndR::new(((self.bits >> (n + 2)) & 1) != 0))
    }
    #[doc = "Bit 2 - reg_ch2_rx_end_int_raw."]
    #[inline(always)]
    pub fn ch2_rx_end(&self) -> ChRxEndR {
        ChRxEndR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - reg_ch2_rx_end_int_raw."]
    #[inline(always)]
    pub fn ch3_rx_end(&self) -> ChRxEndR {
        ChRxEndR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "reg_ch(0-1)_err_int_raw."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `CH0_TX_ERR` field.</div>"]
    #[inline(always)]
    pub fn ch_tx_err(&self, n: u8) -> ChTxErrR {
        #[allow(clippy::no_effect)]
        [(); 2][n as usize];
        ChTxErrR::new(((self.bits >> (n + 4)) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "reg_ch(0-1)_err_int_raw."]
    #[inline(always)]
    pub fn ch_tx_err_iter(&self) -> impl Iterator<Item = ChTxErrR> + '_ {
        (0..2).map(move |n| ChTxErrR::new(((self.bits >> (n + 4)) & 1) != 0))
    }
    #[doc = "Bit 4 - reg_ch0_err_int_raw."]
    #[inline(always)]
    pub fn ch0_tx_err(&self) -> ChTxErrR {
        ChTxErrR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - reg_ch1_err_int_raw."]
    #[inline(always)]
    pub fn ch1_tx_err(&self) -> ChTxErrR {
        ChTxErrR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "reg_ch2_err_int_raw."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `CH2_RX_ERR` field.</div>"]
    #[inline(always)]
    pub fn ch_rx_err(&self, n: u8) -> ChRxErrR {
        #[allow(clippy::no_effect)]
        [(); 2][n as usize];
        ChRxErrR::new(((self.bits >> (n + 6)) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "reg_ch2_err_int_raw."]
    #[inline(always)]
    pub fn ch_rx_err_iter(&self) -> impl Iterator<Item = ChRxErrR> + '_ {
        (0..2).map(move |n| ChRxErrR::new(((self.bits >> (n + 6)) & 1) != 0))
    }
    #[doc = "Bit 6 - reg_ch2_err_int_raw."]
    #[inline(always)]
    pub fn ch2_rx_err(&self) -> ChRxErrR {
        ChRxErrR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - reg_ch2_err_int_raw."]
    #[inline(always)]
    pub fn ch3_rx_err(&self) -> ChRxErrR {
        ChRxErrR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "reg_ch(0-1)_tx_thr_event_int_raw."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `CH0_TX_THR_EVENT` field.</div>"]
    #[inline(always)]
    pub fn ch_tx_thr_event(&self, n: u8) -> ChTxThrEventR {
        #[allow(clippy::no_effect)]
        [(); 2][n as usize];
        ChTxThrEventR::new(((self.bits >> (n + 8)) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "reg_ch(0-1)_tx_thr_event_int_raw."]
    #[inline(always)]
    pub fn ch_tx_thr_event_iter(&self) -> impl Iterator<Item = ChTxThrEventR> + '_ {
        (0..2).map(move |n| ChTxThrEventR::new(((self.bits >> (n + 8)) & 1) != 0))
    }
    #[doc = "Bit 8 - reg_ch0_tx_thr_event_int_raw."]
    #[inline(always)]
    pub fn ch0_tx_thr_event(&self) -> ChTxThrEventR {
        ChTxThrEventR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - reg_ch1_tx_thr_event_int_raw."]
    #[inline(always)]
    pub fn ch1_tx_thr_event(&self) -> ChTxThrEventR {
        ChTxThrEventR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "reg_ch2_rx_thr_event_int_raw."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `CH2_RX_THR_EVENT` field.</div>"]
    #[inline(always)]
    pub fn ch_rx_thr_event(&self, n: u8) -> ChRxThrEventR {
        #[allow(clippy::no_effect)]
        [(); 2][n as usize];
        ChRxThrEventR::new(((self.bits >> (n + 10)) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "reg_ch2_rx_thr_event_int_raw."]
    #[inline(always)]
    pub fn ch_rx_thr_event_iter(&self) -> impl Iterator<Item = ChRxThrEventR> + '_ {
        (0..2).map(move |n| ChRxThrEventR::new(((self.bits >> (n + 10)) & 1) != 0))
    }
    #[doc = "Bit 10 - reg_ch2_rx_thr_event_int_raw."]
    #[inline(always)]
    pub fn ch2_rx_thr_event(&self) -> ChRxThrEventR {
        ChRxThrEventR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - reg_ch2_rx_thr_event_int_raw."]
    #[inline(always)]
    pub fn ch3_rx_thr_event(&self) -> ChRxThrEventR {
        ChRxThrEventR::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "reg_ch(0-1)_tx_loop_int_raw."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `CH0_TX_LOOP` field.</div>"]
    #[inline(always)]
    pub fn ch_tx_loop(&self, n: u8) -> ChTxLoopR {
        #[allow(clippy::no_effect)]
        [(); 2][n as usize];
        ChTxLoopR::new(((self.bits >> (n + 12)) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "reg_ch(0-1)_tx_loop_int_raw."]
    #[inline(always)]
    pub fn ch_tx_loop_iter(&self) -> impl Iterator<Item = ChTxLoopR> + '_ {
        (0..2).map(move |n| ChTxLoopR::new(((self.bits >> (n + 12)) & 1) != 0))
    }
    #[doc = "Bit 12 - reg_ch0_tx_loop_int_raw."]
    #[inline(always)]
    pub fn ch0_tx_loop(&self) -> ChTxLoopR {
        ChTxLoopR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - reg_ch1_tx_loop_int_raw."]
    #[inline(always)]
    pub fn ch1_tx_loop(&self) -> ChTxLoopR {
        ChTxLoopR::new(((self.bits >> 13) & 1) != 0)
    }
}
impl W {
    #[doc = "reg_ch(0-1)_tx_end_int_raw."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `CH0_TX_END` field.</div>"]
    #[inline(always)]
    pub fn ch_tx_end(&mut self, n: u8) -> ChTxEndW<'_, IntRawSpec> {
        #[allow(clippy::no_effect)]
        [(); 2][n as usize];
        ChTxEndW::new(self, n)
    }
    #[doc = "Bit 0 - reg_ch0_tx_end_int_raw."]
    #[inline(always)]
    pub fn ch0_tx_end(&mut self) -> ChTxEndW<'_, IntRawSpec> {
        ChTxEndW::new(self, 0)
    }
    #[doc = "Bit 1 - reg_ch1_tx_end_int_raw."]
    #[inline(always)]
    pub fn ch1_tx_end(&mut self) -> ChTxEndW<'_, IntRawSpec> {
        ChTxEndW::new(self, 1)
    }
    #[doc = "reg_ch2_rx_end_int_raw."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `CH2_RX_END` field.</div>"]
    #[inline(always)]
    pub fn ch_rx_end(&mut self, n: u8) -> ChRxEndW<'_, IntRawSpec> {
        #[allow(clippy::no_effect)]
        [(); 2][n as usize];
        ChRxEndW::new(self, n + 2)
    }
    #[doc = "Bit 2 - reg_ch2_rx_end_int_raw."]
    #[inline(always)]
    pub fn ch2_rx_end(&mut self) -> ChRxEndW<'_, IntRawSpec> {
        ChRxEndW::new(self, 2)
    }
    #[doc = "Bit 3 - reg_ch2_rx_end_int_raw."]
    #[inline(always)]
    pub fn ch3_rx_end(&mut self) -> ChRxEndW<'_, IntRawSpec> {
        ChRxEndW::new(self, 3)
    }
    #[doc = "reg_ch(0-1)_err_int_raw."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `CH0_TX_ERR` field.</div>"]
    #[inline(always)]
    pub fn ch_tx_err(&mut self, n: u8) -> ChTxErrW<'_, IntRawSpec> {
        #[allow(clippy::no_effect)]
        [(); 2][n as usize];
        ChTxErrW::new(self, n + 4)
    }
    #[doc = "Bit 4 - reg_ch0_err_int_raw."]
    #[inline(always)]
    pub fn ch0_tx_err(&mut self) -> ChTxErrW<'_, IntRawSpec> {
        ChTxErrW::new(self, 4)
    }
    #[doc = "Bit 5 - reg_ch1_err_int_raw."]
    #[inline(always)]
    pub fn ch1_tx_err(&mut self) -> ChTxErrW<'_, IntRawSpec> {
        ChTxErrW::new(self, 5)
    }
    #[doc = "reg_ch2_err_int_raw."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `CH2_RX_ERR` field.</div>"]
    #[inline(always)]
    pub fn ch_rx_err(&mut self, n: u8) -> ChRxErrW<'_, IntRawSpec> {
        #[allow(clippy::no_effect)]
        [(); 2][n as usize];
        ChRxErrW::new(self, n + 6)
    }
    #[doc = "Bit 6 - reg_ch2_err_int_raw."]
    #[inline(always)]
    pub fn ch2_rx_err(&mut self) -> ChRxErrW<'_, IntRawSpec> {
        ChRxErrW::new(self, 6)
    }
    #[doc = "Bit 7 - reg_ch2_err_int_raw."]
    #[inline(always)]
    pub fn ch3_rx_err(&mut self) -> ChRxErrW<'_, IntRawSpec> {
        ChRxErrW::new(self, 7)
    }
    #[doc = "reg_ch(0-1)_tx_thr_event_int_raw."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `CH0_TX_THR_EVENT` field.</div>"]
    #[inline(always)]
    pub fn ch_tx_thr_event(&mut self, n: u8) -> ChTxThrEventW<'_, IntRawSpec> {
        #[allow(clippy::no_effect)]
        [(); 2][n as usize];
        ChTxThrEventW::new(self, n + 8)
    }
    #[doc = "Bit 8 - reg_ch0_tx_thr_event_int_raw."]
    #[inline(always)]
    pub fn ch0_tx_thr_event(&mut self) -> ChTxThrEventW<'_, IntRawSpec> {
        ChTxThrEventW::new(self, 8)
    }
    #[doc = "Bit 9 - reg_ch1_tx_thr_event_int_raw."]
    #[inline(always)]
    pub fn ch1_tx_thr_event(&mut self) -> ChTxThrEventW<'_, IntRawSpec> {
        ChTxThrEventW::new(self, 9)
    }
    #[doc = "reg_ch2_rx_thr_event_int_raw."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `CH2_RX_THR_EVENT` field.</div>"]
    #[inline(always)]
    pub fn ch_rx_thr_event(&mut self, n: u8) -> ChRxThrEventW<'_, IntRawSpec> {
        #[allow(clippy::no_effect)]
        [(); 2][n as usize];
        ChRxThrEventW::new(self, n + 10)
    }
    #[doc = "Bit 10 - reg_ch2_rx_thr_event_int_raw."]
    #[inline(always)]
    pub fn ch2_rx_thr_event(&mut self) -> ChRxThrEventW<'_, IntRawSpec> {
        ChRxThrEventW::new(self, 10)
    }
    #[doc = "Bit 11 - reg_ch2_rx_thr_event_int_raw."]
    #[inline(always)]
    pub fn ch3_rx_thr_event(&mut self) -> ChRxThrEventW<'_, IntRawSpec> {
        ChRxThrEventW::new(self, 11)
    }
    #[doc = "reg_ch(0-1)_tx_loop_int_raw."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `CH0_TX_LOOP` field.</div>"]
    #[inline(always)]
    pub fn ch_tx_loop(&mut self, n: u8) -> ChTxLoopW<'_, IntRawSpec> {
        #[allow(clippy::no_effect)]
        [(); 2][n as usize];
        ChTxLoopW::new(self, n + 12)
    }
    #[doc = "Bit 12 - reg_ch0_tx_loop_int_raw."]
    #[inline(always)]
    pub fn ch0_tx_loop(&mut self) -> ChTxLoopW<'_, IntRawSpec> {
        ChTxLoopW::new(self, 12)
    }
    #[doc = "Bit 13 - reg_ch1_tx_loop_int_raw."]
    #[inline(always)]
    pub fn ch1_tx_loop(&mut self) -> ChTxLoopW<'_, IntRawSpec> {
        ChTxLoopW::new(self, 13)
    }
}
#[doc = "RMT_INT_RAW_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`int_raw::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`int_raw::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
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
