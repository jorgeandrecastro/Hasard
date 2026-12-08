#[doc = "Register `gpadc_reg_result` reader"]
pub type R = crate::R<GpadcRegResultSpec>;
#[doc = "Field `gpadc_data_out` reader - "]
pub type GpadcDataOutR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:25"]
    #[inline(always)]
    pub fn gpadc_data_out(&self) -> GpadcDataOutR {
        GpadcDataOutR::new(self.bits & 0x03ff_ffff)
    }
}
#[doc = "gpadc_reg_result register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpadc_reg_result::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpadcRegResultSpec;
impl crate::RegisterSpec for GpadcRegResultSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpadc_reg_result::R`](R) reader structure"]
impl crate::Readable for GpadcRegResultSpec {}
#[doc = "`reset()` method sets gpadc_reg_result to value 0x01ef_0000"]
impl crate::Resettable for GpadcRegResultSpec {
    const RESET_VALUE: u32 = 0x01ef_0000;
}
