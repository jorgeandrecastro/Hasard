#[doc = "Register `ir_fifo_config_0` reader"]
pub type R = crate::R<IrFifoConfig0Spec>;
#[doc = "Register `ir_fifo_config_0` writer"]
pub type W = crate::W<IrFifoConfig0Spec>;
#[doc = "Field `ir_rx_fifo_clr` reader - "]
pub type IrRxFifoClrR = crate::BitReader;
#[doc = "Field `ir_rx_fifo_clr` writer - "]
pub type IrRxFifoClrW<'a, REG> = crate::BitWriter1C<'a, REG>;
#[doc = "Field `ir_rx_fifo_overflow` reader - "]
pub type IrRxFifoOverflowR = crate::BitReader;
#[doc = "Field `ir_rx_fifo_underflow` reader - "]
pub type IrRxFifoUnderflowR = crate::BitReader;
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
    pub fn ir_rx_fifo_clr(&mut self) -> IrRxFifoClrW<'_, IrFifoConfig0Spec> {
        IrRxFifoClrW::new(self, 3)
    }
}
#[doc = "ir_fifo_config_0 (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`ir_fifo_config_0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ir_fifo_config_0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IrFifoConfig0Spec;
impl crate::RegisterSpec for IrFifoConfig0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ir_fifo_config_0::R`](R) reader structure"]
impl crate::Readable for IrFifoConfig0Spec {}
#[doc = "`write(|w| ..)` method takes [`ir_fifo_config_0::W`](W) writer structure"]
impl crate::Writable for IrFifoConfig0Spec {
    type Safety = crate::Unsafe;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0x08;
}
#[doc = "`reset()` method sets ir_fifo_config_0 to value 0"]
impl crate::Resettable for IrFifoConfig0Spec {}
