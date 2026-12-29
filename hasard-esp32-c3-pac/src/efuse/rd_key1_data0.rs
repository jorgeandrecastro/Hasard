#[doc = "Register `RD_KEY1_DATA0` reader"]
pub type R = crate::R<RdKey1Data0Spec>;
#[doc = "Field `KEY1_DATA0` reader - Stores the zeroth 32 bits of KEY1."]
pub type Key1Data0R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Stores the zeroth 32 bits of KEY1."]
    #[inline(always)]
    pub fn key1_data0(&self) -> Key1Data0R {
        Key1Data0R::new(self.bits)
    }
}
#[doc = "Register 0 of BLOCK5 (KEY1).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_key1_data0::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RdKey1Data0Spec;
impl crate::RegisterSpec for RdKey1Data0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rd_key1_data0::R`](R) reader structure"]
impl crate::Readable for RdKey1Data0Spec {}
#[doc = "`reset()` method sets RD_KEY1_DATA0 to value 0"]
impl crate::Resettable for RdKey1Data0Spec {}
