#[doc = "Register `RD_KEY0_DATA6` reader"]
pub type R = crate::R<RdKey0Data6Spec>;
#[doc = "Field `KEY0_DATA6` reader - Stores the sixth 32 bits of KEY0."]
pub type Key0Data6R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Stores the sixth 32 bits of KEY0."]
    #[inline(always)]
    pub fn key0_data6(&self) -> Key0Data6R {
        Key0Data6R::new(self.bits)
    }
}
#[doc = "Register 6 of BLOCK4 (KEY0).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_key0_data6::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RdKey0Data6Spec;
impl crate::RegisterSpec for RdKey0Data6Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rd_key0_data6::R`](R) reader structure"]
impl crate::Readable for RdKey0Data6Spec {}
#[doc = "`reset()` method sets RD_KEY0_DATA6 to value 0"]
impl crate::Resettable for RdKey0Data6Spec {}
