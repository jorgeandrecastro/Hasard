#[doc = "Register `rtc_time_l` reader"]
pub type R = crate::R<RtcTimeLSpec>;
#[doc = "Register `rtc_time_l` writer"]
pub type W = crate::W<RtcTimeLSpec>;
#[doc = "Field `rtc_time_latch_l` reader - "]
pub type RtcTimeLatchLR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31"]
    #[inline(always)]
    pub fn rtc_time_latch_l(&self) -> RtcTimeLatchLR {
        RtcTimeLatchLR::new(self.bits)
    }
}
impl W {}
#[doc = "RTC_TIME_L register\n\nYou can [`read`](crate::Reg::read) this register and get [`rtc_time_l::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rtc_time_l::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RtcTimeLSpec;
impl crate::RegisterSpec for RtcTimeLSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rtc_time_l::R`](R) reader structure"]
impl crate::Readable for RtcTimeLSpec {}
#[doc = "`write(|w| ..)` method takes [`rtc_time_l::W`](W) writer structure"]
impl crate::Writable for RtcTimeLSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets rtc_time_l to value 0"]
impl crate::Resettable for RtcTimeLSpec {}
