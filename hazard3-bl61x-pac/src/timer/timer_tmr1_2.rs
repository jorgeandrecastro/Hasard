#[doc = "Register `timer_tmr1_2` reader"]
pub type R = crate::R<TimerTmr1_2Spec>;
#[doc = "Register `timer_tmr1_2` writer"]
pub type W = crate::W<TimerTmr1_2Spec>;
#[doc = "Field `timer_tmr1_2` reader - "]
pub type TimerTmr1_2R = crate::FieldReader<u32>;
#[doc = "Field `timer_tmr1_2` writer - "]
pub type TimerTmr1_2W<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31"]
    #[inline(always)]
    pub fn timer_tmr1_2(&self) -> TimerTmr1_2R {
        TimerTmr1_2R::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31"]
    #[inline(always)]
    pub fn timer_tmr1_2(&mut self) -> TimerTmr1_2W<'_, TimerTmr1_2Spec> {
        TimerTmr1_2W::new(self, 0)
    }
}
#[doc = "timer_tmr1_2 (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`timer_tmr1_2::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer_tmr1_2::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TimerTmr1_2Spec;
impl crate::RegisterSpec for TimerTmr1_2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`timer_tmr1_2::R`](R) reader structure"]
impl crate::Readable for TimerTmr1_2Spec {}
#[doc = "`write(|w| ..)` method takes [`timer_tmr1_2::W`](W) writer structure"]
impl crate::Writable for TimerTmr1_2Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets timer_tmr1_2 to value 0"]
impl crate::Resettable for TimerTmr1_2Spec {}
