#[doc = "Register `RD_KEY3_DATA1` reader"]
pub type R = crate::R<RdKey3Data1Spec>;
#[doc = "Field `KEY3_DATA1` reader - Stores the first 32 bits of KEY3."]
pub type Key3Data1R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Stores the first 32 bits of KEY3."]
    #[inline(always)]
    pub fn key3_data1(&self) -> Key3Data1R {
        Key3Data1R::new(self.bits)
    }
}
#[doc = "Register 1 of BLOCK7 (KEY3).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_key3_data1::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RdKey3Data1Spec;
impl crate::RegisterSpec for RdKey3Data1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rd_key3_data1::R`](R) reader structure"]
impl crate::Readable for RdKey3Data1Spec {}
#[doc = "`reset()` method sets RD_KEY3_DATA1 to value 0"]
impl crate::Resettable for RdKey3Data1Spec {}
