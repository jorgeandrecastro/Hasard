#[doc = "Register `UNIT0_LOAD_LO` reader"]
pub type R = crate::R<Unit0LoadLoSpec>;
#[doc = "Register `UNIT0_LOAD_LO` writer"]
pub type W = crate::W<Unit0LoadLoSpec>;
#[doc = "Field `TIMER_UNIT0_LOAD_LO` reader - timer unit0 load low 32 bit"]
pub type TimerUnit0LoadLoR = crate::FieldReader<u32>;
#[doc = "Field `TIMER_UNIT0_LOAD_LO` writer - timer unit0 load low 32 bit"]
pub type TimerUnit0LoadLoW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - timer unit0 load low 32 bit"]
    #[inline(always)]
    pub fn timer_unit0_load_lo(&self) -> TimerUnit0LoadLoR {
        TimerUnit0LoadLoR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - timer unit0 load low 32 bit"]
    #[inline(always)]
    pub fn timer_unit0_load_lo(&mut self) -> TimerUnit0LoadLoW<'_, Unit0LoadLoSpec> {
        TimerUnit0LoadLoW::new(self, 0)
    }
}
#[doc = "SYSTIMER_UNIT0_LOAD_LO.\n\nYou can [`read`](crate::Reg::read) this register and get [`unit0_load_lo::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`unit0_load_lo::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Unit0LoadLoSpec;
impl crate::RegisterSpec for Unit0LoadLoSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`unit0_load_lo::R`](R) reader structure"]
impl crate::Readable for Unit0LoadLoSpec {}
#[doc = "`write(|w| ..)` method takes [`unit0_load_lo::W`](W) writer structure"]
impl crate::Writable for Unit0LoadLoSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets UNIT0_LOAD_LO to value 0"]
impl crate::Resettable for Unit0LoadLoSpec {}
