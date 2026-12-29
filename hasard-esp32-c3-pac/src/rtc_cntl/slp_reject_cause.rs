#[doc = "Register `SLP_REJECT_CAUSE` reader"]
pub type R = crate::R<SlpRejectCauseSpec>;
#[doc = "Field `REJECT_CAUSE` reader - sleep reject cause"]
pub type RejectCauseR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:17 - sleep reject cause"]
    #[inline(always)]
    pub fn reject_cause(&self) -> RejectCauseR {
        RejectCauseR::new(self.bits & 0x0003_ffff)
    }
}
#[doc = "RTC_CNTL_RTC_SLP_REJECT_CAUSE_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`slp_reject_cause::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SlpRejectCauseSpec;
impl crate::RegisterSpec for SlpRejectCauseSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`slp_reject_cause::R`](R) reader structure"]
impl crate::Readable for SlpRejectCauseSpec {}
#[doc = "`reset()` method sets SLP_REJECT_CAUSE to value 0"]
impl crate::Resettable for SlpRejectCauseSpec {}
