#[doc = "Register `timer_wcr` reader"]
pub type R = crate::R<TimerWcrSpec>;
#[doc = "Register `timer_wcr` writer"]
pub type W = crate::W<TimerWcrSpec>;
#[doc = "Field `timer_wcr` reader - "]
pub type TimerWcrR = crate::BitReader;
#[doc = "Field `timer_wcr` writer - "]
pub type TimerWcrW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn timer_wcr(&self) -> TimerWcrR {
        TimerWcrR::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn timer_wcr(&mut self) -> TimerWcrW<'_, TimerWcrSpec> {
        TimerWcrW::new(self, 0)
    }
}
#[doc = "timer_wcr (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`timer_wcr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer_wcr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TimerWcrSpec;
impl crate::RegisterSpec for TimerWcrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`timer_wcr::R`](R) reader structure"]
impl crate::Readable for TimerWcrSpec {}
#[doc = "`write(|w| ..)` method takes [`timer_wcr::W`](W) writer structure"]
impl crate::Writable for TimerWcrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets timer_wcr to value 0"]
impl crate::Resettable for TimerWcrSpec {}
