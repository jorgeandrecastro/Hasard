#[doc = "Register `RD_KEY3_DATA0` reader"]
pub type R = crate::R<RdKey3Data0Spec>;
#[doc = "Field `KEY3_DATA0` reader - Stores the zeroth 32 bits of KEY3."]
pub type Key3Data0R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Stores the zeroth 32 bits of KEY3."]
    #[inline(always)]
    pub fn key3_data0(&self) -> Key3Data0R {
        Key3Data0R::new(self.bits)
    }
}
#[doc = "Register 0 of BLOCK7 (KEY3).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_key3_data0::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RdKey3Data0Spec;
impl crate::RegisterSpec for RdKey3Data0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rd_key3_data0::R`](R) reader structure"]
impl crate::Readable for RdKey3Data0Spec {}
#[doc = "`reset()` method sets RD_KEY3_DATA0 to value 0"]
impl crate::Resettable for RdKey3Data0Spec {}
