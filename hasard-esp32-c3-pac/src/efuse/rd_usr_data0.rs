#[doc = "Register `RD_USR_DATA0` reader"]
pub type R = crate::R<RdUsrData0Spec>;
#[doc = "Field `USR_DATA0` reader - Stores the zeroth 32 bits of BLOCK3 (user)."]
pub type UsrData0R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Stores the zeroth 32 bits of BLOCK3 (user)."]
    #[inline(always)]
    pub fn usr_data0(&self) -> UsrData0R {
        UsrData0R::new(self.bits)
    }
}
#[doc = "Register 0 of BLOCK3 (user).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_usr_data0::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RdUsrData0Spec;
impl crate::RegisterSpec for RdUsrData0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rd_usr_data0::R`](R) reader structure"]
impl crate::Readable for RdUsrData0Spec {}
#[doc = "`reset()` method sets RD_USR_DATA0 to value 0"]
impl crate::Resettable for RdUsrData0Spec {}
