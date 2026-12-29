#[doc = "Register `RD_KEY4_DATA1` reader"]
pub type R = crate::R<RdKey4Data1Spec>;
#[doc = "Field `KEY4_DATA1` reader - Stores the first 32 bits of KEY4."]
pub type Key4Data1R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Stores the first 32 bits of KEY4."]
    #[inline(always)]
    pub fn key4_data1(&self) -> Key4Data1R {
        Key4Data1R::new(self.bits)
    }
}
#[doc = "Register 1 of BLOCK8 (KEY4).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_key4_data1::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RdKey4Data1Spec;
impl crate::RegisterSpec for RdKey4Data1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rd_key4_data1::R`](R) reader structure"]
impl crate::Readable for RdKey4Data1Spec {}
#[doc = "`reset()` method sets RD_KEY4_DATA1 to value 0"]
impl crate::Resettable for RdKey4Data1Spec {}
