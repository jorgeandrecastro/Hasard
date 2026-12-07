#[doc = "Register `ir_fifo_rdata` reader"]
pub type R = crate::R<IrFifoRdataSpec>;
#[doc = "Register `ir_fifo_rdata` writer"]
pub type W = crate::W<IrFifoRdataSpec>;
#[doc = "Field `ir_rx_fifo_rdata` reader - "]
pub type IrRxFifoRdataR = crate::FieldReader<u16>;
#[doc = "Field `ir_rx_fifo_rdata` writer - "]
pub type IrRxFifoRdataW<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
impl R {
    #[doc = "Bits 0:15"]
    #[inline(always)]
    pub fn ir_rx_fifo_rdata(&self) -> IrRxFifoRdataR {
        IrRxFifoRdataR::new((self.bits & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15"]
    #[inline(always)]
    pub fn ir_rx_fifo_rdata(&mut self) -> IrRxFifoRdataW<'_, IrFifoRdataSpec> {
        IrRxFifoRdataW::new(self, 0)
    }
}
#[doc = "ir_fifo_rdata (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`ir_fifo_rdata::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ir_fifo_rdata::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IrFifoRdataSpec;
impl crate::RegisterSpec for IrFifoRdataSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ir_fifo_rdata::R`](R) reader structure"]
impl crate::Readable for IrFifoRdataSpec {}
#[doc = "`write(|w| ..)` method takes [`ir_fifo_rdata::W`](W) writer structure"]
impl crate::Writable for IrFifoRdataSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ir_fifo_rdata to value 0"]
impl crate::Resettable for IrFifoRdataSpec {}
