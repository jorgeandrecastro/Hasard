#[doc = "Register `RD_USR_DATA7` reader"]
pub type R = crate::R<RdUsrData7Spec>;
#[doc = "Field `USR_DATA7` reader - Stores the seventh 32 bits of BLOCK3 (user)."]
pub type UsrData7R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Stores the seventh 32 bits of BLOCK3 (user)."]
    #[inline(always)]
    pub fn usr_data7(&self) -> UsrData7R {
        UsrData7R::new(self.bits)
    }
}
#[doc = "Register 7 of BLOCK3 (user).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_usr_data7::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RdUsrData7Spec;
impl crate::RegisterSpec for RdUsrData7Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rd_usr_data7::R`](R) reader structure"]
impl crate::Readable for RdUsrData7Spec {}
#[doc = "`reset()` method sets RD_USR_DATA7 to value 0"]
impl crate::Resettable for RdUsrData7Spec {}
