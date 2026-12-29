#[doc = "Register `RD_KEY3_DATA2` reader"]
pub type R = crate::R<RdKey3Data2Spec>;
#[doc = "Field `KEY3_DATA2` reader - Stores the second 32 bits of KEY3."]
pub type Key3Data2R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Stores the second 32 bits of KEY3."]
    #[inline(always)]
    pub fn key3_data2(&self) -> Key3Data2R {
        Key3Data2R::new(self.bits)
    }
}
#[doc = "Register 2 of BLOCK7 (KEY3).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_key3_data2::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RdKey3Data2Spec;
impl crate::RegisterSpec for RdKey3Data2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rd_key3_data2::R`](R) reader structure"]
impl crate::Readable for RdKey3Data2Spec {}
#[doc = "`reset()` method sets RD_KEY3_DATA2 to value 0"]
impl crate::Resettable for RdKey3Data2Spec {}
