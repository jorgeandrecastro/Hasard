#[doc = "Register `RD_KEY1_DATA7` reader"]
pub type R = crate::R<RdKey1Data7Spec>;
#[doc = "Field `KEY1_DATA7` reader - Stores the seventh 32 bits of KEY1."]
pub type Key1Data7R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Stores the seventh 32 bits of KEY1."]
    #[inline(always)]
    pub fn key1_data7(&self) -> Key1Data7R {
        Key1Data7R::new(self.bits)
    }
}
#[doc = "Register 7 of BLOCK5 (KEY1).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_key1_data7::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RdKey1Data7Spec;
impl crate::RegisterSpec for RdKey1Data7Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rd_key1_data7::R`](R) reader structure"]
impl crate::Readable for RdKey1Data7Spec {}
#[doc = "`reset()` method sets RD_KEY1_DATA7 to value 0"]
impl crate::Resettable for RdKey1Data7Spec {}
