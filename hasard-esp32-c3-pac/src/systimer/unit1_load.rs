#[doc = "Register `UNIT1_LOAD` writer"]
pub type W = crate::W<Unit1LoadSpec>;
#[doc = "Field `TIMER_UNIT1_LOAD` writer - timer unit1 load value"]
pub type TimerUnit1LoadW<'a, REG> = crate::BitWriter<'a, REG>;
impl W {
    #[doc = "Bit 0 - timer unit1 load value"]
    #[inline(always)]
    pub fn timer_unit1_load(&mut self) -> TimerUnit1LoadW<'_, Unit1LoadSpec> {
        TimerUnit1LoadW::new(self, 0)
    }
}
#[doc = "SYSTIMER_UNIT1_LOAD.\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`unit1_load::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Unit1LoadSpec;
impl crate::RegisterSpec for Unit1LoadSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`unit1_load::W`](W) writer structure"]
impl crate::Writable for Unit1LoadSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets UNIT1_LOAD to value 0"]
impl crate::Resettable for Unit1LoadSpec {}
