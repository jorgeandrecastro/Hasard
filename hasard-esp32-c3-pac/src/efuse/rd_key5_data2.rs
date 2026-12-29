#[doc = "Register `RD_KEY5_DATA2` reader"]
pub type R = crate::R<RdKey5Data2Spec>;
#[doc = "Field `KEY5_DATA2` reader - Stores the second 32 bits of KEY5."]
pub type Key5Data2R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Stores the second 32 bits of KEY5."]
    #[inline(always)]
    pub fn key5_data2(&self) -> Key5Data2R {
        Key5Data2R::new(self.bits)
    }
}
#[doc = "Register 2 of BLOCK9 (KEY5).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_key5_data2::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RdKey5Data2Spec;
impl crate::RegisterSpec for RdKey5Data2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rd_key5_data2::R`](R) reader structure"]
impl crate::Readable for RdKey5Data2Spec {}
#[doc = "`reset()` method sets RD_KEY5_DATA2 to value 0"]
impl crate::Resettable for RdKey5Data2Spec {}
