#[doc = "Register `timer_tplcr1` reader"]
pub type R = crate::R<TimerTplcr1Spec>;
#[doc = "Register `timer_tplcr1` writer"]
pub type W = crate::W<TimerTplcr1Spec>;
#[doc = "Field `timer_tplcr1` reader - "]
pub type TimerTplcr1R = crate::FieldReader;
#[doc = "Field `timer_tplcr1` writer - "]
pub type TimerTplcr1W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bits 0:1"]
    #[inline(always)]
    pub fn timer_tplcr1(&self) -> TimerTplcr1R {
        TimerTplcr1R::new((self.bits & 3) as u8)
    }
}
impl W {
    #[doc = "Bits 0:1"]
    #[inline(always)]
    pub fn timer_tplcr1(&mut self) -> TimerTplcr1W<'_, TimerTplcr1Spec> {
        TimerTplcr1W::new(self, 0)
    }
}
#[doc = "timer_tplcr1 (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`timer_tplcr1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer_tplcr1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TimerTplcr1Spec;
impl crate::RegisterSpec for TimerTplcr1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`timer_tplcr1::R`](R) reader structure"]
impl crate::Readable for TimerTplcr1Spec {}
#[doc = "`write(|w| ..)` method takes [`timer_tplcr1::W`](W) writer structure"]
impl crate::Writable for TimerTplcr1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets timer_tplcr1 to value 0"]
impl crate::Resettable for TimerTplcr1Spec {}
