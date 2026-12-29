#[doc = "Register `RD_KEY2_DATA6` reader"]
pub type R = crate::R<RdKey2Data6Spec>;
#[doc = "Field `KEY2_DATA6` reader - Stores the sixth 32 bits of KEY2."]
pub type Key2Data6R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Stores the sixth 32 bits of KEY2."]
    #[inline(always)]
    pub fn key2_data6(&self) -> Key2Data6R {
        Key2Data6R::new(self.bits)
    }
}
#[doc = "Register 6 of BLOCK6 (KEY2).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_key2_data6::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RdKey2Data6Spec;
impl crate::RegisterSpec for RdKey2Data6Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rd_key2_data6::R`](R) reader structure"]
impl crate::Readable for RdKey2Data6Spec {}
#[doc = "`reset()` method sets RD_KEY2_DATA6 to value 0"]
impl crate::Resettable for RdKey2Data6Spec {}
