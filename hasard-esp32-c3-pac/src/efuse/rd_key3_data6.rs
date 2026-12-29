#[doc = "Register `RD_KEY3_DATA6` reader"]
pub type R = crate::R<RdKey3Data6Spec>;
#[doc = "Field `KEY3_DATA6` reader - Stores the sixth 32 bits of KEY3."]
pub type Key3Data6R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Stores the sixth 32 bits of KEY3."]
    #[inline(always)]
    pub fn key3_data6(&self) -> Key3Data6R {
        Key3Data6R::new(self.bits)
    }
}
#[doc = "Register 6 of BLOCK7 (KEY3).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_key3_data6::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RdKey3Data6Spec;
impl crate::RegisterSpec for RdKey3Data6Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rd_key3_data6::R`](R) reader structure"]
impl crate::Readable for RdKey3Data6Spec {}
#[doc = "`reset()` method sets RD_KEY3_DATA6 to value 0"]
impl crate::Resettable for RdKey3Data6Spec {}
