#[doc = "Register `COMP2_LOAD` writer"]
pub type W = crate::W<Comp2LoadSpec>;
#[doc = "Field `TIMER_COMP2_LOAD` writer - timer comp2 load value"]
pub type TimerComp2LoadW<'a, REG> = crate::BitWriter<'a, REG>;
impl W {
    #[doc = "Bit 0 - timer comp2 load value"]
    #[inline(always)]
    pub fn timer_comp2_load(&mut self) -> TimerComp2LoadW<'_, Comp2LoadSpec> {
        TimerComp2LoadW::new(self, 0)
    }
}
#[doc = "SYSTIMER_COMP2_LOAD.\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`comp2_load::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Comp2LoadSpec;
impl crate::RegisterSpec for Comp2LoadSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`comp2_load::W`](W) writer structure"]
impl crate::Writable for Comp2LoadSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets COMP2_LOAD to value 0"]
impl crate::Resettable for Comp2LoadSpec {}
