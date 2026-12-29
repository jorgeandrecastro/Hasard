#[doc = "Register `RD_KEY4_DATA2` reader"]
pub type R = crate::R<RdKey4Data2Spec>;
#[doc = "Field `KEY4_DATA2` reader - Stores the second 32 bits of KEY4."]
pub type Key4Data2R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Stores the second 32 bits of KEY4."]
    #[inline(always)]
    pub fn key4_data2(&self) -> Key4Data2R {
        Key4Data2R::new(self.bits)
    }
}
#[doc = "Register 2 of BLOCK8 (KEY4).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_key4_data2::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RdKey4Data2Spec;
impl crate::RegisterSpec for RdKey4Data2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rd_key4_data2::R`](R) reader structure"]
impl crate::Readable for RdKey4Data2Spec {}
#[doc = "`reset()` method sets RD_KEY4_DATA2 to value 0"]
impl crate::Resettable for RdKey4Data2Spec {}
