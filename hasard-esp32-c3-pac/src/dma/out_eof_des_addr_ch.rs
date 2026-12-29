#[doc = "Register `OUT_EOF_DES_ADDR_CH%s` reader"]
pub type R = crate::R<OutEofDesAddrChSpec>;
#[doc = "Field `OUT_EOF_DES_ADDR` reader - This register stores the address of the outlink descriptor when the EOF bit in this descriptor is 1."]
pub type OutEofDesAddrR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - This register stores the address of the outlink descriptor when the EOF bit in this descriptor is 1."]
    #[inline(always)]
    pub fn out_eof_des_addr(&self) -> OutEofDesAddrR {
        OutEofDesAddrR::new(self.bits)
    }
}
#[doc = "DMA_OUT_EOF_DES_ADDR_CH%s_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`out_eof_des_addr_ch::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct OutEofDesAddrChSpec;
impl crate::RegisterSpec for OutEofDesAddrChSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`out_eof_des_addr_ch::R`](R) reader structure"]
impl crate::Readable for OutEofDesAddrChSpec {}
#[doc = "`reset()` method sets OUT_EOF_DES_ADDR_CH%s to value 0"]
impl crate::Resettable for OutEofDesAddrChSpec {}
