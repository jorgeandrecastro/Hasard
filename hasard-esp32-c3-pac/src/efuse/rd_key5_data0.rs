#[doc = "Register `RD_KEY5_DATA0` reader"]
pub type R = crate::R<RdKey5Data0Spec>;
#[doc = "Field `KEY5_DATA0` reader - Stores the zeroth 32 bits of KEY5."]
pub type Key5Data0R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Stores the zeroth 32 bits of KEY5."]
    #[inline(always)]
    pub fn key5_data0(&self) -> Key5Data0R {
        Key5Data0R::new(self.bits)
    }
}
#[doc = "Register 0 of BLOCK9 (KEY5).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_key5_data0::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RdKey5Data0Spec;
impl crate::RegisterSpec for RdKey5Data0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rd_key5_data0::R`](R) reader structure"]
impl crate::Readable for RdKey5Data0Spec {}
#[doc = "`reset()` method sets RD_KEY5_DATA0 to value 0"]
impl crate::Resettable for RdKey5Data0Spec {}
