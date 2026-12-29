#[doc = "Register `RD_USR_DATA3` reader"]
pub type R = crate::R<RdUsrData3Spec>;
#[doc = "Field `USR_DATA3` reader - Stores the third 32 bits of BLOCK3 (user)."]
pub type UsrData3R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Stores the third 32 bits of BLOCK3 (user)."]
    #[inline(always)]
    pub fn usr_data3(&self) -> UsrData3R {
        UsrData3R::new(self.bits)
    }
}
#[doc = "Register 3 of BLOCK3 (user).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_usr_data3::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RdUsrData3Spec;
impl crate::RegisterSpec for RdUsrData3Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rd_usr_data3::R`](R) reader structure"]
impl crate::Readable for RdUsrData3Spec {}
#[doc = "`reset()` method sets RD_USR_DATA3 to value 0"]
impl crate::Resettable for RdUsrData3Spec {}
