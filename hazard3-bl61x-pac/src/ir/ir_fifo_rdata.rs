#[doc = "Register `ir_fifo_rdata` reader"]
pub type R = crate::R<IrFifoRdataSpec>;
#[doc = "Field `ir_rx_fifo_rdata` reader - "]
pub type IrRxFifoRdataR = crate::FieldReader<u16>;
impl R {
    #[doc = "Bits 0:15"]
    #[inline(always)]
    pub fn ir_rx_fifo_rdata(&self) -> IrRxFifoRdataR {
        IrRxFifoRdataR::new((self.bits & 0xffff) as u16)
    }
}
#[doc = "ir_fifo_rdata (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`ir_fifo_rdata::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IrFifoRdataSpec;
impl crate::RegisterSpec for IrFifoRdataSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ir_fifo_rdata::R`](R) reader structure"]
impl crate::Readable for IrFifoRdataSpec {}
#[doc = "`reset()` method sets ir_fifo_rdata to value 0"]
impl crate::Resettable for IrFifoRdataSpec {}
