#[doc = "Register `TIMER2` reader"]
pub type R = crate::R<Timer2Spec>;
#[doc = "Register `TIMER2` writer"]
pub type W = crate::W<Timer2Spec>;
#[doc = "Field `MIN_TIME_CK8M_OFF` reader - minimal cycles in slow_clk_rtc for CK8M in power down state"]
pub type MinTimeCk8mOffR = crate::FieldReader;
#[doc = "Field `MIN_TIME_CK8M_OFF` writer - minimal cycles in slow_clk_rtc for CK8M in power down state"]
pub type MinTimeCk8mOffW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
impl R {
    #[doc = "Bits 24:31 - minimal cycles in slow_clk_rtc for CK8M in power down state"]
    #[inline(always)]
    pub fn min_time_ck8m_off(&self) -> MinTimeCk8mOffR {
        MinTimeCk8mOffR::new(((self.bits >> 24) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 24:31 - minimal cycles in slow_clk_rtc for CK8M in power down state"]
    #[inline(always)]
    pub fn min_time_ck8m_off(&mut self) -> MinTimeCk8mOffW<'_, Timer2Spec> {
        MinTimeCk8mOffW::new(self, 24)
    }
}
#[doc = "rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`timer2::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer2::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Timer2Spec;
impl crate::RegisterSpec for Timer2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`timer2::R`](R) reader structure"]
impl crate::Readable for Timer2Spec {}
#[doc = "`write(|w| ..)` method takes [`timer2::W`](W) writer structure"]
impl crate::Writable for Timer2Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets TIMER2 to value 0x0100_0000"]
impl crate::Resettable for Timer2Spec {
    const RESET_VALUE: u32 = 0x0100_0000;
}
