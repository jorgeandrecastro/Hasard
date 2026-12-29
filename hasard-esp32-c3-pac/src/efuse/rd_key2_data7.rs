#[doc = "Register `RD_KEY2_DATA7` reader"]
pub type R = crate::R<RdKey2Data7Spec>;
#[doc = "Field `KEY2_DATA7` reader - Stores the seventh 32 bits of KEY2."]
pub type Key2Data7R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Stores the seventh 32 bits of KEY2."]
    #[inline(always)]
    pub fn key2_data7(&self) -> Key2Data7R {
        Key2Data7R::new(self.bits)
    }
}
#[doc = "Register 7 of BLOCK6 (KEY2).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_key2_data7::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RdKey2Data7Spec;
impl crate::RegisterSpec for RdKey2Data7Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rd_key2_data7::R`](R) reader structure"]
impl crate::Readable for RdKey2Data7Spec {}
#[doc = "`reset()` method sets RD_KEY2_DATA7 to value 0"]
impl crate::Resettable for RdKey2Data7Spec {}
