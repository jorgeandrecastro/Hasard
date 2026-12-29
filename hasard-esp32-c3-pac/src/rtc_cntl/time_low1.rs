#[doc = "Register `TIME_LOW1` reader"]
pub type R = crate::R<TimeLow1Spec>;
#[doc = "Field `TIMER_VALUE1_LOW` reader - RTC timer low 32 bits"]
pub type TimerValue1LowR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - RTC timer low 32 bits"]
    #[inline(always)]
    pub fn timer_value1_low(&self) -> TimerValue1LowR {
        TimerValue1LowR::new(self.bits)
    }
}
#[doc = "rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`time_low1::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TimeLow1Spec;
impl crate::RegisterSpec for TimeLow1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`time_low1::R`](R) reader structure"]
impl crate::Readable for TimeLow1Spec {}
#[doc = "`reset()` method sets TIME_LOW1 to value 0"]
impl crate::Resettable for TimeLow1Spec {}
