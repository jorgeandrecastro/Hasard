#[doc = "Register `RD_KEY4_DATA0` reader"]
pub type R = crate::R<RdKey4Data0Spec>;
#[doc = "Field `KEY4_DATA0` reader - Stores the zeroth 32 bits of KEY4."]
pub type Key4Data0R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Stores the zeroth 32 bits of KEY4."]
    #[inline(always)]
    pub fn key4_data0(&self) -> Key4Data0R {
        Key4Data0R::new(self.bits)
    }
}
#[doc = "Register 0 of BLOCK8 (KEY4).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_key4_data0::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RdKey4Data0Spec;
impl crate::RegisterSpec for RdKey4Data0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rd_key4_data0::R`](R) reader structure"]
impl crate::Readable for RdKey4Data0Spec {}
#[doc = "`reset()` method sets RD_KEY4_DATA0 to value 0"]
impl crate::Resettable for RdKey4Data0Spec {}
