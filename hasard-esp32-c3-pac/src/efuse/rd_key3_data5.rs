#[doc = "Register `RD_KEY3_DATA5` reader"]
pub type R = crate::R<RdKey3Data5Spec>;
#[doc = "Field `KEY3_DATA5` reader - Stores the fifth 32 bits of KEY3."]
pub type Key3Data5R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Stores the fifth 32 bits of KEY3."]
    #[inline(always)]
    pub fn key3_data5(&self) -> Key3Data5R {
        Key3Data5R::new(self.bits)
    }
}
#[doc = "Register 5 of BLOCK7 (KEY3).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_key3_data5::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RdKey3Data5Spec;
impl crate::RegisterSpec for RdKey3Data5Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rd_key3_data5::R`](R) reader structure"]
impl crate::Readable for RdKey3Data5Spec {}
#[doc = "`reset()` method sets RD_KEY3_DATA5 to value 0"]
impl crate::Resettable for RdKey3Data5Spec {}
