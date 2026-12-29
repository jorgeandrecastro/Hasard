#[doc = "Register `IN_ERR_EOF_DES_ADDR_CH0` reader"]
pub type R = crate::R<InErrEofDesAddrCh0Spec>;
#[doc = "Field `IN_ERR_EOF_DES_ADDR` reader - This register stores the address of the inlink descriptor when there are some errors in current receiving data. Only used when peripheral is UHCI0."]
pub type InErrEofDesAddrR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - This register stores the address of the inlink descriptor when there are some errors in current receiving data. Only used when peripheral is UHCI0."]
    #[inline(always)]
    pub fn in_err_eof_des_addr(&self) -> InErrEofDesAddrR {
        InErrEofDesAddrR::new(self.bits)
    }
}
#[doc = "DMA_IN_ERR_EOF_DES_ADDR_CH0_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`in_err_eof_des_addr_ch0::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct InErrEofDesAddrCh0Spec;
impl crate::RegisterSpec for InErrEofDesAddrCh0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`in_err_eof_des_addr_ch0::R`](R) reader structure"]
impl crate::Readable for InErrEofDesAddrCh0Spec {}
#[doc = "`reset()` method sets IN_ERR_EOF_DES_ADDR_CH0 to value 0"]
impl crate::Resettable for InErrEofDesAddrCh0Spec {}
