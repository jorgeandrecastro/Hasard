#[doc = "Register `COMP0_LOAD` writer"]
pub type W = crate::W<Comp0LoadSpec>;
#[doc = "Field `TIMER_COMP0_LOAD` writer - timer comp0 load value"]
pub type TimerComp0LoadW<'a, REG> = crate::BitWriter<'a, REG>;
impl W {
    #[doc = "Bit 0 - timer comp0 load value"]
    #[inline(always)]
    pub fn timer_comp0_load(&mut self) -> TimerComp0LoadW<'_, Comp0LoadSpec> {
        TimerComp0LoadW::new(self, 0)
    }
}
#[doc = "SYSTIMER_COMP0_LOAD.\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`comp0_load::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Comp0LoadSpec;
impl crate::RegisterSpec for Comp0LoadSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`comp0_load::W`](W) writer structure"]
impl crate::Writable for Comp0LoadSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets COMP0_LOAD to value 0"]
impl crate::Resettable for Comp0LoadSpec {}
