#[doc = "Register `RD_KEY3_DATA4` reader"]
pub type R = crate::R<RdKey3Data4Spec>;
#[doc = "Field `KEY3_DATA4` reader - Stores the fourth 32 bits of KEY3."]
pub type Key3Data4R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Stores the fourth 32 bits of KEY3."]
    #[inline(always)]
    pub fn key3_data4(&self) -> Key3Data4R {
        Key3Data4R::new(self.bits)
    }
}
#[doc = "Register 4 of BLOCK7 (KEY3).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_key3_data4::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RdKey3Data4Spec;
impl crate::RegisterSpec for RdKey3Data4Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rd_key3_data4::R`](R) reader structure"]
impl crate::Readable for RdKey3Data4Spec {}
#[doc = "`reset()` method sets RD_KEY3_DATA4 to value 0"]
impl crate::Resettable for RdKey3Data4Spec {}
