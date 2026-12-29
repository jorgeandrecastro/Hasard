#[doc = "Register `TIME_LOW0` reader"]
pub type R = crate::R<TimeLow0Spec>;
#[doc = "Field `TIMER_VALUE0_LOW` reader - RTC timer low 32 bits"]
pub type TimerValue0LowR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - RTC timer low 32 bits"]
    #[inline(always)]
    pub fn timer_value0_low(&self) -> TimerValue0LowR {
        TimerValue0LowR::new(self.bits)
    }
}
#[doc = "rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`time_low0::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TimeLow0Spec;
impl crate::RegisterSpec for TimeLow0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`time_low0::R`](R) reader structure"]
impl crate::Readable for TimeLow0Spec {}
#[doc = "`reset()` method sets TIME_LOW0 to value 0"]
impl crate::Resettable for TimeLow0Spec {}
