#[doc = "Register `RD_KEY2_DATA3` reader"]
pub type R = crate::R<RdKey2Data3Spec>;
#[doc = "Field `KEY2_DATA3` reader - Stores the third 32 bits of KEY2."]
pub type Key2Data3R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Stores the third 32 bits of KEY2."]
    #[inline(always)]
    pub fn key2_data3(&self) -> Key2Data3R {
        Key2Data3R::new(self.bits)
    }
}
#[doc = "Register 3 of BLOCK6 (KEY2).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_key2_data3::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RdKey2Data3Spec;
impl crate::RegisterSpec for RdKey2Data3Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rd_key2_data3::R`](R) reader structure"]
impl crate::Readable for RdKey2Data3Spec {}
#[doc = "`reset()` method sets RD_KEY2_DATA3 to value 0"]
impl crate::Resettable for RdKey2Data3Spec {}
