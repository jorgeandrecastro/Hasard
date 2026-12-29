#[doc = "Register `UNIT0_LOAD` writer"]
pub type W = crate::W<Unit0LoadSpec>;
#[doc = "Field `TIMER_UNIT0_LOAD` writer - timer unit0 load value"]
pub type TimerUnit0LoadW<'a, REG> = crate::BitWriter<'a, REG>;
impl W {
    #[doc = "Bit 0 - timer unit0 load value"]
    #[inline(always)]
    pub fn timer_unit0_load(&mut self) -> TimerUnit0LoadW<'_, Unit0LoadSpec> {
        TimerUnit0LoadW::new(self, 0)
    }
}
#[doc = "SYSTIMER_UNIT0_LOAD.\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`unit0_load::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Unit0LoadSpec;
impl crate::RegisterSpec for Unit0LoadSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`unit0_load::W`](W) writer structure"]
impl crate::Writable for Unit0LoadSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets UNIT0_LOAD to value 0"]
impl crate::Resettable for Unit0LoadSpec {}
