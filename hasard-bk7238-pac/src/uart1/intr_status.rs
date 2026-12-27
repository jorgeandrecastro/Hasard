#[doc = "Register `intr_status` reader"]
pub type R = crate::R<IntrStatusSpec>;
#[doc = "Register `intr_status` writer"]
pub type W = crate::W<IntrStatusSpec>;
#[doc = "Field `tx_fifo_need_write_sta` reader - "]
pub type TxFifoNeedWriteStaR = crate::BitReader;
#[doc = "Field `tx_fifo_need_write_sta` writer - "]
pub type TxFifoNeedWriteStaW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `rx_fifo_need_read_sta` reader - "]
pub type RxFifoNeedReadStaR = crate::BitReader;
#[doc = "Field `rx_fifo_need_read_sta` writer - "]
pub type RxFifoNeedReadStaW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `rx_fifo_over_flow_sta` reader - "]
pub type RxFifoOverFlowStaR = crate::BitReader;
#[doc = "Field `rx_fifo_over_flow_sta` writer - "]
pub type RxFifoOverFlowStaW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `uart_rx_parity_err_sta` reader - "]
pub type UartRxParityErrStaR = crate::BitReader;
#[doc = "Field `uart_rx_parity_err_sta` writer - "]
pub type UartRxParityErrStaW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `uart_rx_stop_err_sta` reader - "]
pub type UartRxStopErrStaR = crate::BitReader;
#[doc = "Field `uart_rx_stop_err_sta` writer - "]
pub type UartRxStopErrStaW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `uart_tx_stop_end_sta` reader - "]
pub type UartTxStopEndStaR = crate::BitReader;
#[doc = "Field `uart_tx_stop_end_sta` writer - "]
pub type UartTxStopEndStaW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `uart_rx_stop_end_sta` reader - "]
pub type UartRxStopEndStaR = crate::BitReader;
#[doc = "Field `uart_rx_stop_end_sta` writer - "]
pub type UartRxStopEndStaW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `uart_rxd_wakeup_sta` reader - "]
pub type UartRxdWakeupStaR = crate::BitReader;
#[doc = "Field `uart_rxd_wakeup_sta` writer - "]
pub type UartRxdWakeupStaW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn tx_fifo_need_write_sta(&self) -> TxFifoNeedWriteStaR {
        TxFifoNeedWriteStaR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn rx_fifo_need_read_sta(&self) -> RxFifoNeedReadStaR {
        RxFifoNeedReadStaR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn rx_fifo_over_flow_sta(&self) -> RxFifoOverFlowStaR {
        RxFifoOverFlowStaR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn uart_rx_parity_err_sta(&self) -> UartRxParityErrStaR {
        UartRxParityErrStaR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn uart_rx_stop_err_sta(&self) -> UartRxStopErrStaR {
        UartRxStopErrStaR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn uart_tx_stop_end_sta(&self) -> UartTxStopEndStaR {
        UartTxStopEndStaR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn uart_rx_stop_end_sta(&self) -> UartRxStopEndStaR {
        UartRxStopEndStaR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn uart_rxd_wakeup_sta(&self) -> UartRxdWakeupStaR {
        UartRxdWakeupStaR::new(((self.bits >> 7) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn tx_fifo_need_write_sta(&mut self) -> TxFifoNeedWriteStaW<'_, IntrStatusSpec> {
        TxFifoNeedWriteStaW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn rx_fifo_need_read_sta(&mut self) -> RxFifoNeedReadStaW<'_, IntrStatusSpec> {
        RxFifoNeedReadStaW::new(self, 1)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn rx_fifo_over_flow_sta(&mut self) -> RxFifoOverFlowStaW<'_, IntrStatusSpec> {
        RxFifoOverFlowStaW::new(self, 2)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn uart_rx_parity_err_sta(&mut self) -> UartRxParityErrStaW<'_, IntrStatusSpec> {
        UartRxParityErrStaW::new(self, 3)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn uart_rx_stop_err_sta(&mut self) -> UartRxStopErrStaW<'_, IntrStatusSpec> {
        UartRxStopErrStaW::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn uart_tx_stop_end_sta(&mut self) -> UartTxStopEndStaW<'_, IntrStatusSpec> {
        UartTxStopEndStaW::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn uart_rx_stop_end_sta(&mut self) -> UartRxStopEndStaW<'_, IntrStatusSpec> {
        UartRxStopEndStaW::new(self, 6)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn uart_rxd_wakeup_sta(&mut self) -> UartRxdWakeupStaW<'_, IntrStatusSpec> {
        UartRxdWakeupStaW::new(self, 7)
    }
}
#[doc = "intr_status register\n\nYou can [`read`](crate::Reg::read) this register and get [`intr_status::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`intr_status::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IntrStatusSpec;
impl crate::RegisterSpec for IntrStatusSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`intr_status::R`](R) reader structure"]
impl crate::Readable for IntrStatusSpec {}
#[doc = "`write(|w| ..)` method takes [`intr_status::W`](W) writer structure"]
impl crate::Writable for IntrStatusSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets intr_status to value 0"]
impl crate::Resettable for IntrStatusSpec {}
