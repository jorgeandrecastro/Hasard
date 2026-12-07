#[doc = "Register `timer_tplvr1` reader"]
pub type R = crate::R<TimerTplvr1Spec>;
#[doc = "Register `timer_tplvr1` writer"]
pub type W = crate::W<TimerTplvr1Spec>;
#[doc = "Field `timer_tplvr1` reader - "]
pub type TimerTplvr1R = crate::FieldReader<u32>;
#[doc = "Field `timer_tplvr1` writer - "]
pub type TimerTplvr1W<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31"]
    #[inline(always)]
    pub fn timer_tplvr1(&self) -> TimerTplvr1R {
        TimerTplvr1R::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31"]
    #[inline(always)]
    pub fn timer_tplvr1(&mut self) -> TimerTplvr1W<'_, TimerTplvr1Spec> {
        TimerTplvr1W::new(self, 0)
    }
}
#[doc = "timer_tplvr1 (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`timer_tplvr1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer_tplvr1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TimerTplvr1Spec;
impl crate::RegisterSpec for TimerTplvr1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`timer_tplvr1::R`](R) reader structure"]
impl crate::Readable for TimerTplvr1Spec {}
#[doc = "`write(|w| ..)` method takes [`timer_tplvr1::W`](W) writer structure"]
impl crate::Writable for TimerTplvr1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets timer_tplvr1 to value 0"]
impl crate::Resettable for TimerTplvr1Spec {}
