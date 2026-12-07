#[doc = "Register `rtc_cfg0` reader"]
pub type R = crate::R<RtcCfg0Spec>;
#[doc = "Register `rtc_cfg0` writer"]
pub type W = crate::W<RtcCfg0Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "rtc_cfg0 register\n\nYou can [`read`](crate::Reg::read) this register and get [`rtc_cfg0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rtc_cfg0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RtcCfg0Spec;
impl crate::RegisterSpec for RtcCfg0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rtc_cfg0::R`](R) reader structure"]
impl crate::Readable for RtcCfg0Spec {}
#[doc = "`write(|w| ..)` method takes [`rtc_cfg0::W`](W) writer structure"]
impl crate::Writable for RtcCfg0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets rtc_cfg0 to value 0"]
impl crate::Resettable for RtcCfg0Spec {}
