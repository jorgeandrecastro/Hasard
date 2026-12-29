#[doc = "Register `RD_USR_DATA4` reader"]
pub type R = crate::R<RdUsrData4Spec>;
#[doc = "Field `USR_DATA4` reader - Stores the fourth 32 bits of BLOCK3 (user)."]
pub type UsrData4R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Stores the fourth 32 bits of BLOCK3 (user)."]
    #[inline(always)]
    pub fn usr_data4(&self) -> UsrData4R {
        UsrData4R::new(self.bits)
    }
}
#[doc = "Register 4 of BLOCK3 (user).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_usr_data4::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RdUsrData4Spec;
impl crate::RegisterSpec for RdUsrData4Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rd_usr_data4::R`](R) reader structure"]
impl crate::Readable for RdUsrData4Spec {}
#[doc = "`reset()` method sets RD_USR_DATA4 to value 0"]
impl crate::Resettable for RdUsrData4Spec {}
