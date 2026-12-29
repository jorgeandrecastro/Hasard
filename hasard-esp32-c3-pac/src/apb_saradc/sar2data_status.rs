#[doc = "Register `SAR2DATA_STATUS` reader"]
pub type R = crate::R<Sar2dataStatusSpec>;
#[doc = "Field `APB_SARADC2_DATA` reader - saradc2 data"]
pub type ApbSaradc2DataR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:16 - saradc2 data"]
    #[inline(always)]
    pub fn apb_saradc2_data(&self) -> ApbSaradc2DataR {
        ApbSaradc2DataR::new(self.bits & 0x0001_ffff)
    }
}
#[doc = "digital saradc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`sar2data_status::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Sar2dataStatusSpec;
impl crate::RegisterSpec for Sar2dataStatusSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`sar2data_status::R`](R) reader structure"]
impl crate::Readable for Sar2dataStatusSpec {}
#[doc = "`reset()` method sets SAR2DATA_STATUS to value 0"]
impl crate::Resettable for Sar2dataStatusSpec {}
