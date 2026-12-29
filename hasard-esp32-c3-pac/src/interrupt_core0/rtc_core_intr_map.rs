#[doc = "Register `RTC_CORE_INTR_MAP` reader"]
pub type R = crate::R<RtcCoreIntrMapSpec>;
#[doc = "Register `RTC_CORE_INTR_MAP` writer"]
pub type W = crate::W<RtcCoreIntrMapSpec>;
#[doc = "Field `RTC_CORE_INTR_MAP` reader - reg_core0_rtc_core_intr_map"]
pub type RtcCoreIntrMapR = crate::FieldReader;
#[doc = "Field `RTC_CORE_INTR_MAP` writer - reg_core0_rtc_core_intr_map"]
pub type RtcCoreIntrMapW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
impl R {
    #[doc = "Bits 0:4 - reg_core0_rtc_core_intr_map"]
    #[inline(always)]
    pub fn rtc_core_intr_map(&self) -> RtcCoreIntrMapR {
        RtcCoreIntrMapR::new((self.bits & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:4 - reg_core0_rtc_core_intr_map"]
    #[inline(always)]
    pub fn rtc_core_intr_map(&mut self) -> RtcCoreIntrMapW<'_, RtcCoreIntrMapSpec> {
        RtcCoreIntrMapW::new(self, 0)
    }
}
#[doc = "rtc intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`rtc_core_intr_map::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rtc_core_intr_map::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RtcCoreIntrMapSpec;
impl crate::RegisterSpec for RtcCoreIntrMapSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rtc_core_intr_map::R`](R) reader structure"]
impl crate::Readable for RtcCoreIntrMapSpec {}
#[doc = "`write(|w| ..)` method takes [`rtc_core_intr_map::W`](W) writer structure"]
impl crate::Writable for RtcCoreIntrMapSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets RTC_CORE_INTR_MAP to value 0"]
impl crate::Resettable for RtcCoreIntrMapSpec {}
