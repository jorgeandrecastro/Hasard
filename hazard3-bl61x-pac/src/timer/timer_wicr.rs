#[doc = "Register `timer_wicr` reader"]
pub type R = crate::R<TimerWicrSpec>;
#[doc = "Register `timer_wicr` writer"]
pub type W = crate::W<TimerWicrSpec>;
#[doc = "Field `timer_wiclr` reader - "]
pub type TimerWiclrR = crate::BitReader;
#[doc = "Field `timer_wiclr` writer - "]
pub type TimerWiclrW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn timer_wiclr(&self) -> TimerWiclrR {
        TimerWiclrR::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn timer_wiclr(&mut self) -> TimerWiclrW<'_, TimerWicrSpec> {
        TimerWiclrW::new(self, 0)
    }
}
#[doc = "timer_wicr (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`timer_wicr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer_wicr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TimerWicrSpec;
impl crate::RegisterSpec for TimerWicrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`timer_wicr::R`](R) reader structure"]
impl crate::Readable for TimerWicrSpec {}
#[doc = "`write(|w| ..)` method takes [`timer_wicr::W`](W) writer structure"]
impl crate::Writable for TimerWicrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets timer_wicr to value 0"]
impl crate::Resettable for TimerWicrSpec {}
