#[doc = "Register `intr_enable` reader"]
pub type R = crate::R<IntrEnableSpec>;
#[doc = "Register `intr_enable` writer"]
pub type W = crate::W<IntrEnableSpec>;
#[doc = "Field `tx_fifo_need_write_en` reader - "]
pub type TxFifoNeedWriteEnR = crate::BitReader;
#[doc = "Field `tx_fifo_need_write_en` writer - "]
pub type TxFifoNeedWriteEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `rx_fifo_need_read_en` reader - "]
pub type RxFifoNeedReadEnR = crate::BitReader;
#[doc = "Field `rx_fifo_need_read_en` writer - "]
pub type RxFifoNeedReadEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `rx_fifo_over_flow_en` reader - "]
pub type RxFifoOverFlowEnR = crate::BitReader;
#[doc = "Field `rx_fifo_over_flow_en` writer - "]
pub type RxFifoOverFlowEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `uart_rx_parity_err_en` reader - "]
pub type UartRxParityErrEnR = crate::BitReader;
#[doc = "Field `uart_rx_parity_err_en` writer - "]
pub type UartRxParityErrEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `uart_rx_stop_err_en` reader - "]
pub type UartRxStopErrEnR = crate::BitReader;
#[doc = "Field `uart_rx_stop_err_en` writer - "]
pub type UartRxStopErrEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `uart_tx_stop_end_en` reader - "]
pub type UartTxStopEndEnR = crate::BitReader;
#[doc = "Field `uart_tx_stop_end_en` writer - "]
pub type UartTxStopEndEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `uart_rx_stop_end_en` reader - "]
pub type UartRxStopEndEnR = crate::BitReader;
#[doc = "Field `uart_rx_stop_end_en` writer - "]
pub type UartRxStopEndEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `uart_rxd_wakeup_en` reader - "]
pub type UartRxdWakeupEnR = crate::BitReader;
#[doc = "Field `uart_rxd_wakeup_en` writer - "]
pub type UartRxdWakeupEnW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn tx_fifo_need_write_en(&self) -> TxFifoNeedWriteEnR {
        TxFifoNeedWriteEnR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn rx_fifo_need_read_en(&self) -> RxFifoNeedReadEnR {
        RxFifoNeedReadEnR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn rx_fifo_over_flow_en(&self) -> RxFifoOverFlowEnR {
        RxFifoOverFlowEnR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn uart_rx_parity_err_en(&self) -> UartRxParityErrEnR {
        UartRxParityErrEnR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn uart_rx_stop_err_en(&self) -> UartRxStopErrEnR {
        UartRxStopErrEnR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn uart_tx_stop_end_en(&self) -> UartTxStopEndEnR {
        UartTxStopEndEnR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn uart_rx_stop_end_en(&self) -> UartRxStopEndEnR {
        UartRxStopEndEnR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn uart_rxd_wakeup_en(&self) -> UartRxdWakeupEnR {
        UartRxdWakeupEnR::new(((self.bits >> 7) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn tx_fifo_need_write_en(&mut self) -> TxFifoNeedWriteEnW<'_, IntrEnableSpec> {
        TxFifoNeedWriteEnW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn rx_fifo_need_read_en(&mut self) -> RxFifoNeedReadEnW<'_, IntrEnableSpec> {
        RxFifoNeedReadEnW::new(self, 1)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn rx_fifo_over_flow_en(&mut self) -> RxFifoOverFlowEnW<'_, IntrEnableSpec> {
        RxFifoOverFlowEnW::new(self, 2)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn uart_rx_parity_err_en(&mut self) -> UartRxParityErrEnW<'_, IntrEnableSpec> {
        UartRxParityErrEnW::new(self, 3)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn uart_rx_stop_err_en(&mut self) -> UartRxStopErrEnW<'_, IntrEnableSpec> {
        UartRxStopErrEnW::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn uart_tx_stop_end_en(&mut self) -> UartTxStopEndEnW<'_, IntrEnableSpec> {
        UartTxStopEndEnW::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn uart_rx_stop_end_en(&mut self) -> UartRxStopEndEnW<'_, IntrEnableSpec> {
        UartRxStopEndEnW::new(self, 6)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn uart_rxd_wakeup_en(&mut self) -> UartRxdWakeupEnW<'_, IntrEnableSpec> {
        UartRxdWakeupEnW::new(self, 7)
    }
}
#[doc = "intr_enable register\n\nYou can [`read`](crate::Reg::read) this register and get [`intr_enable::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`intr_enable::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IntrEnableSpec;
impl crate::RegisterSpec for IntrEnableSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`intr_enable::R`](R) reader structure"]
impl crate::Readable for IntrEnableSpec {}
#[doc = "`write(|w| ..)` method takes [`intr_enable::W`](W) writer structure"]
impl crate::Writable for IntrEnableSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets intr_enable to value 0"]
impl crate::Resettable for IntrEnableSpec {}
