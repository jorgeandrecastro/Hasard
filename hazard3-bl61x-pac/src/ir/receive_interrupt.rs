#[doc = "Register `receive_interrupt` reader"]
pub type R = crate::R<ReceiveInterruptSpec>;
#[doc = "Register `receive_interrupt` writer"]
pub type W = crate::W<ReceiveInterruptSpec>;
#[doc = "Field `ir_rx_fifo_cnt` reader - "]
pub type IrRxFifoCntR = crate::FieldReader;
#[doc = "Field `ir_rx_fifo_cnt` writer - "]
pub type IrRxFifoCntW<'a, REG> = crate::FieldWriter<'a, REG, 7>;
#[doc = "Field `ir_rx_fifo_th` reader - "]
pub type IrRxFifoThR = crate::FieldReader;
#[doc = "Field `ir_rx_fifo_th` writer - "]
pub type IrRxFifoThW<'a, REG> = crate::FieldWriter<'a, REG, 6>;
impl R {
    #[doc = "Bits 8:14"]
    #[inline(always)]
    pub fn ir_rx_fifo_cnt(&self) -> IrRxFifoCntR {
        IrRxFifoCntR::new(((self.bits >> 8) & 0x7f) as u8)
    }
    #[doc = "Bits 24:29"]
    #[inline(always)]
    pub fn ir_rx_fifo_th(&self) -> IrRxFifoThR {
        IrRxFifoThR::new(((self.bits >> 24) & 0x3f) as u8)
    }
}
impl W {
    #[doc = "Bits 8:14"]
    #[inline(always)]
    pub fn ir_rx_fifo_cnt(&mut self) -> IrRxFifoCntW<'_, ReceiveInterruptSpec> {
        IrRxFifoCntW::new(self, 8)
    }
    #[doc = "Bits 24:29"]
    #[inline(always)]
    pub fn ir_rx_fifo_th(&mut self) -> IrRxFifoThW<'_, ReceiveInterruptSpec> {
        IrRxFifoThW::new(self, 24)
    }
}
#[doc = "??\n\nYou can [`read`](crate::Reg::read) this register and get [`receive_interrupt::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`receive_interrupt::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ReceiveInterruptSpec;
impl crate::RegisterSpec for ReceiveInterruptSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`receive_interrupt::R`](R) reader structure"]
impl crate::Readable for ReceiveInterruptSpec {}
#[doc = "`write(|w| ..)` method takes [`receive_interrupt::W`](W) writer structure"]
impl crate::Writable for ReceiveInterruptSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets receive_interrupt to value 0"]
impl crate::Resettable for ReceiveInterruptSpec {}
