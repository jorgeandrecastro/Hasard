#[doc = "Register `RD_KEY4_DATA5` reader"]
pub type R = crate::R<RdKey4Data5Spec>;
#[doc = "Field `KEY4_DATA5` reader - Stores the fifth 32 bits of KEY4."]
pub type Key4Data5R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Stores the fifth 32 bits of KEY4."]
    #[inline(always)]
    pub fn key4_data5(&self) -> Key4Data5R {
        Key4Data5R::new(self.bits)
    }
}
#[doc = "Register 5 of BLOCK8 (KEY4).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_key4_data5::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RdKey4Data5Spec;
impl crate::RegisterSpec for RdKey4Data5Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rd_key4_data5::R`](R) reader structure"]
impl crate::Readable for RdKey4Data5Spec {}
#[doc = "`reset()` method sets RD_KEY4_DATA5 to value 0"]
impl crate::Resettable for RdKey4Data5Spec {}
