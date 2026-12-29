#[doc = "Register `RD_KEY2_DATA4` reader"]
pub type R = crate::R<RdKey2Data4Spec>;
#[doc = "Field `KEY2_DATA4` reader - Stores the fourth 32 bits of KEY2."]
pub type Key2Data4R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Stores the fourth 32 bits of KEY2."]
    #[inline(always)]
    pub fn key2_data4(&self) -> Key2Data4R {
        Key2Data4R::new(self.bits)
    }
}
#[doc = "Register 4 of BLOCK6 (KEY2).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_key2_data4::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RdKey2Data4Spec;
impl crate::RegisterSpec for RdKey2Data4Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rd_key2_data4::R`](R) reader structure"]
impl crate::Readable for RdKey2Data4Spec {}
#[doc = "`reset()` method sets RD_KEY2_DATA4 to value 0"]
impl crate::Resettable for RdKey2Data4Spec {}
