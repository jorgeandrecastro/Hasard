#[doc = "Register `RD_KEY0_DATA7` reader"]
pub type R = crate::R<RdKey0Data7Spec>;
#[doc = "Field `KEY0_DATA7` reader - Stores the seventh 32 bits of KEY0."]
pub type Key0Data7R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Stores the seventh 32 bits of KEY0."]
    #[inline(always)]
    pub fn key0_data7(&self) -> Key0Data7R {
        Key0Data7R::new(self.bits)
    }
}
#[doc = "Register 7 of BLOCK4 (KEY0).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_key0_data7::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RdKey0Data7Spec;
impl crate::RegisterSpec for RdKey0Data7Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rd_key0_data7::R`](R) reader structure"]
impl crate::Readable for RdKey0Data7Spec {}
#[doc = "`reset()` method sets RD_KEY0_DATA7 to value 0"]
impl crate::Resettable for RdKey0Data7Spec {}
