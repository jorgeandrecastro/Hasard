#[doc = "Register `timer_tplcr0` reader"]
pub type R = crate::R<TimerTplcr0Spec>;
#[doc = "Register `timer_tplcr0` writer"]
pub type W = crate::W<TimerTplcr0Spec>;
#[doc = "Field `timer_tplcr0` reader - "]
pub type TimerTplcr0R = crate::FieldReader;
#[doc = "Field `timer_tplcr0` writer - "]
pub type TimerTplcr0W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bits 0:1"]
    #[inline(always)]
    pub fn timer_tplcr0(&self) -> TimerTplcr0R {
        TimerTplcr0R::new((self.bits & 3) as u8)
    }
}
impl W {
    #[doc = "Bits 0:1"]
    #[inline(always)]
    pub fn timer_tplcr0(&mut self) -> TimerTplcr0W<'_, TimerTplcr0Spec> {
        TimerTplcr0W::new(self, 0)
    }
}
#[doc = "timer_tplcr0 (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`timer_tplcr0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer_tplcr0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TimerTplcr0Spec;
impl crate::RegisterSpec for TimerTplcr0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`timer_tplcr0::R`](R) reader structure"]
impl crate::Readable for TimerTplcr0Spec {}
#[doc = "`write(|w| ..)` method takes [`timer_tplcr0::W`](W) writer structure"]
impl crate::Writable for TimerTplcr0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets timer_tplcr0 to value 0"]
impl crate::Resettable for TimerTplcr0Spec {}
