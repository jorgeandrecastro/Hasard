#[doc = "Register `RD_KEY5_DATA1` reader"]
pub type R = crate::R<RdKey5Data1Spec>;
#[doc = "Field `KEY5_DATA1` reader - Stores the first 32 bits of KEY5."]
pub type Key5Data1R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Stores the first 32 bits of KEY5."]
    #[inline(always)]
    pub fn key5_data1(&self) -> Key5Data1R {
        Key5Data1R::new(self.bits)
    }
}
#[doc = "Register 1 of BLOCK9 (KEY5).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_key5_data1::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RdKey5Data1Spec;
impl crate::RegisterSpec for RdKey5Data1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rd_key5_data1::R`](R) reader structure"]
impl crate::Readable for RdKey5Data1Spec {}
#[doc = "`reset()` method sets RD_KEY5_DATA1 to value 0"]
impl crate::Resettable for RdKey5Data1Spec {}
