#[doc = "Register `RD_KEY4_DATA6` reader"]
pub type R = crate::R<RdKey4Data6Spec>;
#[doc = "Field `KEY4_DATA6` reader - Stores the sixth 32 bits of KEY4."]
pub type Key4Data6R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Stores the sixth 32 bits of KEY4."]
    #[inline(always)]
    pub fn key4_data6(&self) -> Key4Data6R {
        Key4Data6R::new(self.bits)
    }
}
#[doc = "Register 6 of BLOCK8 (KEY4).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_key4_data6::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RdKey4Data6Spec;
impl crate::RegisterSpec for RdKey4Data6Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rd_key4_data6::R`](R) reader structure"]
impl crate::Readable for RdKey4Data6Spec {}
#[doc = "`reset()` method sets RD_KEY4_DATA6 to value 0"]
impl crate::Resettable for RdKey4Data6Spec {}
