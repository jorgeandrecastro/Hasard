#[doc = "Register `RD_USR_DATA6` reader"]
pub type R = crate::R<RdUsrData6Spec>;
#[doc = "Field `USR_DATA6` reader - Stores the sixth 32 bits of BLOCK3 (user)."]
pub type UsrData6R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Stores the sixth 32 bits of BLOCK3 (user)."]
    #[inline(always)]
    pub fn usr_data6(&self) -> UsrData6R {
        UsrData6R::new(self.bits)
    }
}
#[doc = "Register 6 of BLOCK3 (user).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_usr_data6::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RdUsrData6Spec;
impl crate::RegisterSpec for RdUsrData6Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rd_usr_data6::R`](R) reader structure"]
impl crate::Readable for RdUsrData6Spec {}
#[doc = "`reset()` method sets RD_USR_DATA6 to value 0"]
impl crate::Resettable for RdUsrData6Spec {}
