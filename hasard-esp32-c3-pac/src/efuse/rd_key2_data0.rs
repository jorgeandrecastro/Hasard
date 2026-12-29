#[doc = "Register `RD_KEY2_DATA0` reader"]
pub type R = crate::R<RdKey2Data0Spec>;
#[doc = "Field `KEY2_DATA0` reader - Stores the zeroth 32 bits of KEY2."]
pub type Key2Data0R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Stores the zeroth 32 bits of KEY2."]
    #[inline(always)]
    pub fn key2_data0(&self) -> Key2Data0R {
        Key2Data0R::new(self.bits)
    }
}
#[doc = "Register 0 of BLOCK6 (KEY2).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_key2_data0::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RdKey2Data0Spec;
impl crate::RegisterSpec for RdKey2Data0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rd_key2_data0::R`](R) reader structure"]
impl crate::Readable for RdKey2Data0Spec {}
#[doc = "`reset()` method sets RD_KEY2_DATA0 to value 0"]
impl crate::Resettable for RdKey2Data0Spec {}
