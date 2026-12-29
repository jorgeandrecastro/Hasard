#[doc = "Register `RD_USR_DATA5` reader"]
pub type R = crate::R<RdUsrData5Spec>;
#[doc = "Field `USR_DATA5` reader - Stores the fifth 32 bits of BLOCK3 (user)."]
pub type UsrData5R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Stores the fifth 32 bits of BLOCK3 (user)."]
    #[inline(always)]
    pub fn usr_data5(&self) -> UsrData5R {
        UsrData5R::new(self.bits)
    }
}
#[doc = "Register 5 of BLOCK3 (user).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_usr_data5::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RdUsrData5Spec;
impl crate::RegisterSpec for RdUsrData5Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rd_usr_data5::R`](R) reader structure"]
impl crate::Readable for RdUsrData5Spec {}
#[doc = "`reset()` method sets RD_USR_DATA5 to value 0"]
impl crate::Resettable for RdUsrData5Spec {}
