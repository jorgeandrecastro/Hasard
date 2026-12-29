#[doc = "Register `RD_USR_DATA1` reader"]
pub type R = crate::R<RdUsrData1Spec>;
#[doc = "Field `USR_DATA1` reader - Stores the first 32 bits of BLOCK3 (user)."]
pub type UsrData1R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Stores the first 32 bits of BLOCK3 (user)."]
    #[inline(always)]
    pub fn usr_data1(&self) -> UsrData1R {
        UsrData1R::new(self.bits)
    }
}
#[doc = "Register 1 of BLOCK3 (user).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_usr_data1::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RdUsrData1Spec;
impl crate::RegisterSpec for RdUsrData1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rd_usr_data1::R`](R) reader structure"]
impl crate::Readable for RdUsrData1Spec {}
#[doc = "`reset()` method sets RD_USR_DATA1 to value 0"]
impl crate::Resettable for RdUsrData1Spec {}
