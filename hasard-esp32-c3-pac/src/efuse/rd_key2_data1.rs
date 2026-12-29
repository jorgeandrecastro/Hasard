#[doc = "Register `RD_KEY2_DATA1` reader"]
pub type R = crate::R<RdKey2Data1Spec>;
#[doc = "Field `KEY2_DATA1` reader - Stores the first 32 bits of KEY2."]
pub type Key2Data1R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Stores the first 32 bits of KEY2."]
    #[inline(always)]
    pub fn key2_data1(&self) -> Key2Data1R {
        Key2Data1R::new(self.bits)
    }
}
#[doc = "Register 1 of BLOCK6 (KEY2).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_key2_data1::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RdKey2Data1Spec;
impl crate::RegisterSpec for RdKey2Data1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rd_key2_data1::R`](R) reader structure"]
impl crate::Readable for RdKey2Data1Spec {}
#[doc = "`reset()` method sets RD_KEY2_DATA1 to value 0"]
impl crate::Resettable for RdKey2Data1Spec {}
