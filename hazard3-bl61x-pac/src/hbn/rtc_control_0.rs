#[doc = "Register `rtc_control_0` reader"]
pub type R = crate::R<RtcControl0Spec>;
#[doc = "Register `rtc_control_0` writer"]
pub type W = crate::W<RtcControl0Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "Real-Time Clock control and reset register 0\n\nYou can [`read`](crate::Reg::read) this register and get [`rtc_control_0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rtc_control_0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RtcControl0Spec;
impl crate::RegisterSpec for RtcControl0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rtc_control_0::R`](R) reader structure"]
impl crate::Readable for RtcControl0Spec {}
#[doc = "`write(|w| ..)` method takes [`rtc_control_0::W`](W) writer structure"]
impl crate::Writable for RtcControl0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets rtc_control_0 to value 0"]
impl crate::Resettable for RtcControl0Spec {}
