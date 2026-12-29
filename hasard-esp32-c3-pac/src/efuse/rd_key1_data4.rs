#[doc = "Register `RD_KEY1_DATA4` reader"]
pub type R = crate::R<RdKey1Data4Spec>;
#[doc = "Field `KEY1_DATA4` reader - Stores the fourth 32 bits of KEY1."]
pub type Key1Data4R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Stores the fourth 32 bits of KEY1."]
    #[inline(always)]
    pub fn key1_data4(&self) -> Key1Data4R {
        Key1Data4R::new(self.bits)
    }
}
#[doc = "Register 4 of BLOCK5 (KEY1).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_key1_data4::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RdKey1Data4Spec;
impl crate::RegisterSpec for RdKey1Data4Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rd_key1_data4::R`](R) reader structure"]
impl crate::Readable for RdKey1Data4Spec {}
#[doc = "`reset()` method sets RD_KEY1_DATA4 to value 0"]
impl crate::Resettable for RdKey1Data4Spec {}
