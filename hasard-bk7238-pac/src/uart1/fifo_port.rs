#[doc = "Register `fifo_port` reader"]
pub type R = crate::R<FifoPortSpec>;
#[doc = "Register `fifo_port` writer"]
pub type W = crate::W<FifoPortSpec>;
#[doc = "Field `uart_tx_fifo_din` reader - "]
pub type UartTxFifoDinR = crate::FieldReader;
#[doc = "Field `uart_tx_fifo_din` writer - "]
pub type UartTxFifoDinW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `uart_rx_fifo_dout` reader - "]
pub type UartRxFifoDoutR = crate::FieldReader;
#[doc = "Field `uart_rx_fifo_dout` writer - "]
pub type UartRxFifoDoutW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
impl R {
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn uart_tx_fifo_din(&self) -> UartTxFifoDinR {
        UartTxFifoDinR::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15"]
    #[inline(always)]
    pub fn uart_rx_fifo_dout(&self) -> UartRxFifoDoutR {
        UartRxFifoDoutR::new(((self.bits >> 8) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn uart_tx_fifo_din(&mut self) -> UartTxFifoDinW<'_, FifoPortSpec> {
        UartTxFifoDinW::new(self, 0)
    }
    #[doc = "Bits 8:15"]
    #[inline(always)]
    pub fn uart_rx_fifo_dout(&mut self) -> UartRxFifoDoutW<'_, FifoPortSpec> {
        UartRxFifoDoutW::new(self, 8)
    }
}
#[doc = "fifo_port register\n\nYou can [`read`](crate::Reg::read) this register and get [`fifo_port::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`fifo_port::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct FifoPortSpec;
impl crate::RegisterSpec for FifoPortSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`fifo_port::R`](R) reader structure"]
impl crate::Readable for FifoPortSpec {}
#[doc = "`write(|w| ..)` method takes [`fifo_port::W`](W) writer structure"]
impl crate::Writable for FifoPortSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets fifo_port to value 0"]
impl crate::Resettable for FifoPortSpec {}
