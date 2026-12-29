#[doc = "Register `OUT_EOF_BFR_DES_ADDR_CH2` reader"]
pub type R = crate::R<OutEofBfrDesAddrCh2Spec>;
#[doc = "Field `OUT_EOF_BFR_DES_ADDR` reader - This register stores the address of the outlink descriptor before the last outlink descriptor."]
pub type OutEofBfrDesAddrR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - This register stores the address of the outlink descriptor before the last outlink descriptor."]
    #[inline(always)]
    pub fn out_eof_bfr_des_addr(&self) -> OutEofBfrDesAddrR {
        OutEofBfrDesAddrR::new(self.bits)
    }
}
#[doc = "DMA_OUT_EOF_BFR_DES_ADDR_CH2_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`out_eof_bfr_des_addr_ch2::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct OutEofBfrDesAddrCh2Spec;
impl crate::RegisterSpec for OutEofBfrDesAddrCh2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`out_eof_bfr_des_addr_ch2::R`](R) reader structure"]
impl crate::Readable for OutEofBfrDesAddrCh2Spec {}
#[doc = "`reset()` method sets OUT_EOF_BFR_DES_ADDR_CH2 to value 0"]
impl crate::Resettable for OutEofBfrDesAddrCh2Spec {}
