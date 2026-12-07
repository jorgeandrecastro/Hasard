#[doc = "Register `timer_tplvr0` reader"]
pub type R = crate::R<TimerTplvr0Spec>;
#[doc = "Register `timer_tplvr0` writer"]
pub type W = crate::W<TimerTplvr0Spec>;
#[doc = "Field `timer_tplvr0` reader - "]
pub type TimerTplvr0R = crate::FieldReader<u32>;
#[doc = "Field `timer_tplvr0` writer - "]
pub type TimerTplvr0W<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31"]
    #[inline(always)]
    pub fn timer_tplvr0(&self) -> TimerTplvr0R {
        TimerTplvr0R::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31"]
    #[inline(always)]
    pub fn timer_tplvr0(&mut self) -> TimerTplvr0W<'_, TimerTplvr0Spec> {
        TimerTplvr0W::new(self, 0)
    }
}
#[doc = "timer_tplvr0 (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`timer_tplvr0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer_tplvr0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TimerTplvr0Spec;
impl crate::RegisterSpec for TimerTplvr0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`timer_tplvr0::R`](R) reader structure"]
impl crate::Readable for TimerTplvr0Spec {}
#[doc = "`write(|w| ..)` method takes [`timer_tplvr0::W`](W) writer structure"]
impl crate::Writable for TimerTplvr0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets timer_tplvr0 to value 0"]
impl crate::Resettable for TimerTplvr0Spec {}
