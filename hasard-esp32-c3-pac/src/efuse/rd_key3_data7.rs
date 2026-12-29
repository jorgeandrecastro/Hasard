#[doc = "Register `RD_KEY3_DATA7` reader"]
pub type R = crate::R<RdKey3Data7Spec>;
#[doc = "Field `KEY3_DATA7` reader - Stores the seventh 32 bits of KEY3."]
pub type Key3Data7R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Stores the seventh 32 bits of KEY3."]
    #[inline(always)]
    pub fn key3_data7(&self) -> Key3Data7R {
        Key3Data7R::new(self.bits)
    }
}
#[doc = "Register 7 of BLOCK7 (KEY3).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_key3_data7::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RdKey3Data7Spec;
impl crate::RegisterSpec for RdKey3Data7Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rd_key3_data7::R`](R) reader structure"]
impl crate::Readable for RdKey3Data7Spec {}
#[doc = "`reset()` method sets RD_KEY3_DATA7 to value 0"]
impl crate::Resettable for RdKey3Data7Spec {}
