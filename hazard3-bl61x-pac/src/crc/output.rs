#[doc = "Register `output` reader"]
pub type R = crate::R<OutputSpec>;
#[doc = "Field `checksum` reader - Read checksum from peripheral"]
pub type ChecksumR = crate::FieldReader<u16>;
impl R {
    #[doc = "Bits 0:15 - Read checksum from peripheral"]
    #[inline(always)]
    pub fn checksum(&self) -> ChecksumR {
        ChecksumR::new((self.bits & 0xffff) as u16)
    }
}
#[doc = "Checksum output register\n\nYou can [`read`](crate::Reg::read) this register and get [`output::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct OutputSpec;
impl crate::RegisterSpec for OutputSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`output::R`](R) reader structure"]
impl crate::Readable for OutputSpec {}
#[doc = "`reset()` method sets output to value 0"]
impl crate::Resettable for OutputSpec {}
