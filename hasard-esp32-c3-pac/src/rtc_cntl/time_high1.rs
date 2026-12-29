#[doc = "Register `TIME_HIGH1` reader"]
pub type R = crate::R<TimeHigh1Spec>;
#[doc = "Field `TIMER_VALUE1_HIGH` reader - RTC timer high 16 bits"]
pub type TimerValue1HighR = crate::FieldReader<u16>;
impl R {
    #[doc = "Bits 0:15 - RTC timer high 16 bits"]
    #[inline(always)]
    pub fn timer_value1_high(&self) -> TimerValue1HighR {
        TimerValue1HighR::new((self.bits & 0xffff) as u16)
    }
}
#[doc = "rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`time_high1::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TimeHigh1Spec;
impl crate::RegisterSpec for TimeHigh1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`time_high1::R`](R) reader structure"]
impl crate::Readable for TimeHigh1Spec {}
#[doc = "`reset()` method sets TIME_HIGH1 to value 0"]
impl crate::Resettable for TimeHigh1Spec {}
