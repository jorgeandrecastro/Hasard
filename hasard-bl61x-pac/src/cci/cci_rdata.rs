#[doc = "Register `cci_rdata` reader"]
pub type R = crate::R<CciRdataSpec>;
#[doc = "Field `apb_cci_rdata` reader - "]
pub type ApbCciRdataR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31"]
    #[inline(always)]
    pub fn apb_cci_rdata(&self) -> ApbCciRdataR {
        ApbCciRdataR::new(self.bits)
    }
}
#[doc = "cci_rdata register\n\nYou can [`read`](crate::Reg::read) this register and get [`cci_rdata::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CciRdataSpec;
impl crate::RegisterSpec for CciRdataSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cci_rdata::R`](R) reader structure"]
impl crate::Readable for CciRdataSpec {}
#[doc = "`reset()` method sets cci_rdata to value 0"]
impl crate::Resettable for CciRdataSpec {}
