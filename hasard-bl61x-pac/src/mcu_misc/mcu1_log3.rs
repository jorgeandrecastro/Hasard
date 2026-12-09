#[doc = "Register `mcu1_log3` reader"]
pub type R = crate::R<Mcu1Log3Spec>;
#[doc = "Field `sts_mcu1_mstatus` reader - "]
pub type StsMcu1MstatusR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31"]
    #[inline(always)]
    pub fn sts_mcu1_mstatus(&self) -> StsMcu1MstatusR {
        StsMcu1MstatusR::new(self.bits)
    }
}
#[doc = "mcu1_log3 register\n\nYou can [`read`](crate::Reg::read) this register and get [`mcu1_log3::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Mcu1Log3Spec;
impl crate::RegisterSpec for Mcu1Log3Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mcu1_log3::R`](R) reader structure"]
impl crate::Readable for Mcu1Log3Spec {}
#[doc = "`reset()` method sets mcu1_log3 to value 0"]
impl crate::Resettable for Mcu1Log3Spec {}
