#[doc = "Register `mcu1_log2` reader"]
pub type R = crate::R<Mcu1Log2Spec>;
#[doc = "Field `sts_mcu1_mintstatus` reader - "]
pub type StsMcu1MintstatusR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31"]
    #[inline(always)]
    pub fn sts_mcu1_mintstatus(&self) -> StsMcu1MintstatusR {
        StsMcu1MintstatusR::new(self.bits)
    }
}
#[doc = "mcu1_log2 register\n\nYou can [`read`](crate::Reg::read) this register and get [`mcu1_log2::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Mcu1Log2Spec;
impl crate::RegisterSpec for Mcu1Log2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mcu1_log2::R`](R) reader structure"]
impl crate::Readable for Mcu1Log2Spec {}
#[doc = "`reset()` method sets mcu1_log2 to value 0"]
impl crate::Resettable for Mcu1Log2Spec {}
