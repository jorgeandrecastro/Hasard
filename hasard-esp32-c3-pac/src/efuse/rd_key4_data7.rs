#[doc = "Register `RD_KEY4_DATA7` reader"]
pub type R = crate::R<RdKey4Data7Spec>;
#[doc = "Field `KEY4_DATA7` reader - Stores the seventh 32 bits of KEY4."]
pub type Key4Data7R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Stores the seventh 32 bits of KEY4."]
    #[inline(always)]
    pub fn key4_data7(&self) -> Key4Data7R {
        Key4Data7R::new(self.bits)
    }
}
#[doc = "Register 7 of BLOCK8 (KEY4).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_key4_data7::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RdKey4Data7Spec;
impl crate::RegisterSpec for RdKey4Data7Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rd_key4_data7::R`](R) reader structure"]
impl crate::Readable for RdKey4Data7Spec {}
#[doc = "`reset()` method sets RD_KEY4_DATA7 to value 0"]
impl crate::Resettable for RdKey4Data7Spec {}
