#[doc = "Register `TIME_HIGH0` reader"]
pub type R = crate::R<TimeHigh0Spec>;
#[doc = "Field `TIMER_VALUE0_HIGH` reader - RTC timer high 16 bits"]
pub type TimerValue0HighR = crate::FieldReader<u16>;
impl R {
    #[doc = "Bits 0:15 - RTC timer high 16 bits"]
    #[inline(always)]
    pub fn timer_value0_high(&self) -> TimerValue0HighR {
        TimerValue0HighR::new((self.bits & 0xffff) as u16)
    }
}
#[doc = "rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`time_high0::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TimeHigh0Spec;
impl crate::RegisterSpec for TimeHigh0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`time_high0::R`](R) reader structure"]
impl crate::Readable for TimeHigh0Spec {}
#[doc = "`reset()` method sets TIME_HIGH0 to value 0"]
impl crate::Resettable for TimeHigh0Spec {}
