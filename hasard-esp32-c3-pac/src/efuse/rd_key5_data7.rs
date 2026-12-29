#[doc = "Register `RD_KEY5_DATA7` reader"]
pub type R = crate::R<RdKey5Data7Spec>;
#[doc = "Field `KEY5_DATA7` reader - Stores the seventh 32 bits of KEY5."]
pub type Key5Data7R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Stores the seventh 32 bits of KEY5."]
    #[inline(always)]
    pub fn key5_data7(&self) -> Key5Data7R {
        Key5Data7R::new(self.bits)
    }
}
#[doc = "Register 7 of BLOCK9 (KEY5).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_key5_data7::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RdKey5Data7Spec;
impl crate::RegisterSpec for RdKey5Data7Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rd_key5_data7::R`](R) reader structure"]
impl crate::Readable for RdKey5Data7Spec {}
#[doc = "`reset()` method sets RD_KEY5_DATA7 to value 0"]
impl crate::Resettable for RdKey5Data7Spec {}
