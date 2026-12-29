#[doc = "Register `RD_USR_DATA2` reader"]
pub type R = crate::R<RdUsrData2Spec>;
#[doc = "Field `USR_DATA2` reader - Stores the second 32 bits of BLOCK3 (user)."]
pub type UsrData2R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Stores the second 32 bits of BLOCK3 (user)."]
    #[inline(always)]
    pub fn usr_data2(&self) -> UsrData2R {
        UsrData2R::new(self.bits)
    }
}
#[doc = "Register 2 of BLOCK3 (user).\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_usr_data2::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RdUsrData2Spec;
impl crate::RegisterSpec for RdUsrData2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rd_usr_data2::R`](R) reader structure"]
impl crate::Readable for RdUsrData2Spec {}
#[doc = "`reset()` method sets RD_USR_DATA2 to value 0"]
impl crate::Resettable for RdUsrData2Spec {}
