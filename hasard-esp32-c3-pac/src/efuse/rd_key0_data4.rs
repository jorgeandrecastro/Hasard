#[doc = "Register `RD_KEY0_DATA4` reader"]
pub type R = crate::R<RdKey0Data4Spec>;
#[doc = "Field `KEY0_DATA4` reader - Stores the fourth 32 bits of KEY0."]
pub type Key0Data4R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Stores the fourth 32 bits of KEY0."]
    #[inline(always)]
    pub fn key0_data4(&self) -> Key0Data4R {
        Key0Data4R::new(self.bits)
    }
}
#[doc = "Register 4 of BLOCK4 (KEY0).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_key0_data4::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RdKey0Data4Spec;
impl crate::RegisterSpec for RdKey0Data4Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rd_key0_data4::R`](R) reader structure"]
impl crate::Readable for RdKey0Data4Spec {}
#[doc = "`reset()` method sets RD_KEY0_DATA4 to value 0"]
impl crate::Resettable for RdKey0Data4Spec {}
