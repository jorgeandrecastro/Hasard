#[doc = "Register `receive_config` reader"]
pub type R = crate::R<ReceiveConfigSpec>;
#[doc = "Register `receive_config` writer"]
pub type W = crate::W<ReceiveConfigSpec>;
#[doc = "Field `ir_rx_fifo_clr` reader - "]
pub type IrRxFifoClrR = crate::BitReader;
#[doc = "Field `ir_rx_fifo_clr` writer - "]
pub type IrRxFifoClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ir_rx_fifo_overflow` reader - "]
pub type IrRxFifoOverflowR = crate::BitReader;
#[doc = "Field `ir_rx_fifo_overflow` writer - "]
pub type IrRxFifoOverflowW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ir_rx_fifo_underflow` reader - "]
pub type IrRxFifoUnderflowR = crate::BitReader;
#[doc = "Field `ir_rx_fifo_underflow` writer - "]
pub type IrRxFifoUnderflowW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn ir_rx_fifo_clr(&self) -> IrRxFifoClrR {
        IrRxFifoClrR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn ir_rx_fifo_overflow(&self) -> IrRxFifoOverflowR {
        IrRxFifoOverflowR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn ir_rx_fifo_underflow(&self) -> IrRxFifoUnderflowR {
        IrRxFifoUnderflowR::new(((self.bits >> 7) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn ir_rx_fifo_clr(&mut self) -> IrRxFifoClrW<'_, ReceiveConfigSpec> {
        IrRxFifoClrW::new(self, 3)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn ir_rx_fifo_overflow(&mut self) -> IrRxFifoOverflowW<'_, ReceiveConfigSpec> {
        IrRxFifoOverflowW::new(self, 6)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn ir_rx_fifo_underflow(&mut self) -> IrRxFifoUnderflowW<'_, ReceiveConfigSpec> {
        IrRxFifoUnderflowW::new(self, 7)
    }
}
#[doc = "??\n\nYou can [`read`](crate::Reg::read) this register and get [`receive_config::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`receive_config::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ReceiveConfigSpec;
impl crate::RegisterSpec for ReceiveConfigSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`receive_config::R`](R) reader structure"]
impl crate::Readable for ReceiveConfigSpec {}
#[doc = "`write(|w| ..)` method takes [`receive_config::W`](W) writer structure"]
impl crate::Writable for ReceiveConfigSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets receive_config to value 0"]
impl crate::Resettable for ReceiveConfigSpec {}
