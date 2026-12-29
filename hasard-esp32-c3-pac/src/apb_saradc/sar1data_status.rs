#[doc = "Register `SAR1DATA_STATUS` reader"]
pub type R = crate::R<Sar1dataStatusSpec>;
#[doc = "Field `APB_SARADC1_DATA` reader - saradc1 data"]
pub type ApbSaradc1DataR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:16 - saradc1 data"]
    #[inline(always)]
    pub fn apb_saradc1_data(&self) -> ApbSaradc1DataR {
        ApbSaradc1DataR::new(self.bits & 0x0001_ffff)
    }
}
#[doc = "digital saradc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`sar1data_status::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Sar1dataStatusSpec;
impl crate::RegisterSpec for Sar1dataStatusSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`sar1data_status::R`](R) reader structure"]
impl crate::Readable for Sar1dataStatusSpec {}
#[doc = "`reset()` method sets SAR1DATA_STATUS to value 0"]
impl crate::Resettable for Sar1dataStatusSpec {}
