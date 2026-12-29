#[doc = "Register `IN_SUC_EOF_DES_ADDR_CH0` reader"]
pub type R = crate::R<InSucEofDesAddrCh0Spec>;
#[doc = "Field `IN_SUC_EOF_DES_ADDR` reader - This register stores the address of the inlink descriptor when the EOF bit in this descriptor is 1."]
pub type InSucEofDesAddrR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - This register stores the address of the inlink descriptor when the EOF bit in this descriptor is 1."]
    #[inline(always)]
    pub fn in_suc_eof_des_addr(&self) -> InSucEofDesAddrR {
        InSucEofDesAddrR::new(self.bits)
    }
}
#[doc = "DMA_IN_SUC_EOF_DES_ADDR_CH0_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`in_suc_eof_des_addr_ch0::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct InSucEofDesAddrCh0Spec;
impl crate::RegisterSpec for InSucEofDesAddrCh0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`in_suc_eof_des_addr_ch0::R`](R) reader structure"]
impl crate::Readable for InSucEofDesAddrCh0Spec {}
#[doc = "`reset()` method sets IN_SUC_EOF_DES_ADDR_CH0 to value 0"]
impl crate::Resettable for InSucEofDesAddrCh0Spec {}
