#[doc = "Register `SLP_WAKEUP_CAUSE` reader"]
pub type R = crate::R<SlpWakeupCauseSpec>;
#[doc = "Field `WAKEUP_CAUSE` reader - sleep wakeup cause"]
pub type WakeupCauseR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:16 - sleep wakeup cause"]
    #[inline(always)]
    pub fn wakeup_cause(&self) -> WakeupCauseR {
        WakeupCauseR::new(self.bits & 0x0001_ffff)
    }
}
#[doc = "RTC_CNTL_RTC_SLP_WAKEUP_CAUSE_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`slp_wakeup_cause::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SlpWakeupCauseSpec;
impl crate::RegisterSpec for SlpWakeupCauseSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`slp_wakeup_cause::R`](R) reader structure"]
impl crate::Readable for SlpWakeupCauseSpec {}
#[doc = "`reset()` method sets SLP_WAKEUP_CAUSE to value 0"]
impl crate::Resettable for SlpWakeupCauseSpec {}
