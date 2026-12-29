#[doc = "Register `RD_KEY4_DATA4` reader"]
pub type R = crate::R<RdKey4Data4Spec>;
#[doc = "Field `KEY4_DATA4` reader - Stores the fourth 32 bits of KEY4."]
pub type Key4Data4R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Stores the fourth 32 bits of KEY4."]
    #[inline(always)]
    pub fn key4_data4(&self) -> Key4Data4R {
        Key4Data4R::new(self.bits)
    }
}
#[doc = "Register 4 of BLOCK8 (KEY4).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_key4_data4::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RdKey4Data4Spec;
impl crate::RegisterSpec for RdKey4Data4Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rd_key4_data4::R`](R) reader structure"]
impl crate::Readable for RdKey4Data4Spec {}
#[doc = "`reset()` method sets RD_KEY4_DATA4 to value 0"]
impl crate::Resettable for RdKey4Data4Spec {}
