#[doc = "Register `SAR2_STATUS` reader"]
pub type R = crate::R<Sar2StatusSpec>;
#[doc = "Field `SARADC_SAR2_STATUS` reader - saradc2 status about data and channel"]
pub type SaradcSar2StatusR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - saradc2 status about data and channel"]
    #[inline(always)]
    pub fn saradc_sar2_status(&self) -> SaradcSar2StatusR {
        SaradcSar2StatusR::new(self.bits)
    }
}
#[doc = "digital saradc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`sar2_status::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Sar2StatusSpec;
impl crate::RegisterSpec for Sar2StatusSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`sar2_status::R`](R) reader structure"]
impl crate::Readable for Sar2StatusSpec {}
#[doc = "`reset()` method sets SAR2_STATUS to value 0"]
impl crate::Resettable for Sar2StatusSpec {}
