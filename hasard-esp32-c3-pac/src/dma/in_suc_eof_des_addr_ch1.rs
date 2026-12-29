#[doc = "Register `IN_SUC_EOF_DES_ADDR_CH1` reader"]
pub type R = crate::R<InSucEofDesAddrCh1Spec>;
#[doc = "Field `IN_SUC_EOF_DES_ADDR` reader - This register stores the address of the inlink descriptor when the EOF bit in this descriptor is 1."]
pub type InSucEofDesAddrR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - This register stores the address of the inlink descriptor when the EOF bit in this descriptor is 1."]
    #[inline(always)]
    pub fn in_suc_eof_des_addr(&self) -> InSucEofDesAddrR {
        InSucEofDesAddrR::new(self.bits)
    }
}
#[doc = "DMA_IN_SUC_EOF_DES_ADDR_CH1_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`in_suc_eof_des_addr_ch1::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct InSucEofDesAddrCh1Spec;
impl crate::RegisterSpec for InSucEofDesAddrCh1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`in_suc_eof_des_addr_ch1::R`](R) reader structure"]
impl crate::Readable for InSucEofDesAddrCh1Spec {}
#[doc = "`reset()` method sets IN_SUC_EOF_DES_ADDR_CH1 to value 0"]
impl crate::Resettable for InSucEofDesAddrCh1Spec {}
