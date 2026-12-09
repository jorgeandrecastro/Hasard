#[doc = "Register `timer_tmr1_0` reader"]
pub type R = crate::R<TimerTmr1_0Spec>;
#[doc = "Register `timer_tmr1_0` writer"]
pub type W = crate::W<TimerTmr1_0Spec>;
#[doc = "Field `timer_tmr1_0` reader - "]
pub type TimerTmr1_0R = crate::FieldReader<u32>;
#[doc = "Field `timer_tmr1_0` writer - "]
pub type TimerTmr1_0W<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31"]
    #[inline(always)]
    pub fn timer_tmr1_0(&self) -> TimerTmr1_0R {
        TimerTmr1_0R::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31"]
    #[inline(always)]
    pub fn timer_tmr1_0(&mut self) -> TimerTmr1_0W<'_, TimerTmr1_0Spec> {
        TimerTmr1_0W::new(self, 0)
    }
}
#[doc = "timer_tmr1_0 (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`timer_tmr1_0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer_tmr1_0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TimerTmr1_0Spec;
impl crate::RegisterSpec for TimerTmr1_0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`timer_tmr1_0::R`](R) reader structure"]
impl crate::Readable for TimerTmr1_0Spec {}
#[doc = "`write(|w| ..)` method takes [`timer_tmr1_0::W`](W) writer structure"]
impl crate::Writable for TimerTmr1_0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets timer_tmr1_0 to value 0"]
impl crate::Resettable for TimerTmr1_0Spec {}
