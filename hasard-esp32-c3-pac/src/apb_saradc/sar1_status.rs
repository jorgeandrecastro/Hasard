#[doc = "Register `SAR1_STATUS` reader"]
pub type R = crate::R<Sar1StatusSpec>;
#[doc = "Field `SARADC_SAR1_STATUS` reader - saradc1 status about data and channel"]
pub type SaradcSar1StatusR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - saradc1 status about data and channel"]
    #[inline(always)]
    pub fn saradc_sar1_status(&self) -> SaradcSar1StatusR {
        SaradcSar1StatusR::new(self.bits)
    }
}
#[doc = "digital saradc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`sar1_status::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Sar1StatusSpec;
impl crate::RegisterSpec for Sar1StatusSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`sar1_status::R`](R) reader structure"]
impl crate::Readable for Sar1StatusSpec {}
#[doc = "`reset()` method sets SAR1_STATUS to value 0"]
impl crate::Resettable for Sar1StatusSpec {}
