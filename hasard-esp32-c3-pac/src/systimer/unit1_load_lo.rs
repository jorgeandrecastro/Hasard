#[doc = "Register `UNIT1_LOAD_LO` reader"]
pub type R = crate::R<Unit1LoadLoSpec>;
#[doc = "Register `UNIT1_LOAD_LO` writer"]
pub type W = crate::W<Unit1LoadLoSpec>;
#[doc = "Field `TIMER_UNIT1_LOAD_LO` reader - timer unit1 load low 32 bit"]
pub type TimerUnit1LoadLoR = crate::FieldReader<u32>;
#[doc = "Field `TIMER_UNIT1_LOAD_LO` writer - timer unit1 load low 32 bit"]
pub type TimerUnit1LoadLoW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - timer unit1 load low 32 bit"]
    #[inline(always)]
    pub fn timer_unit1_load_lo(&self) -> TimerUnit1LoadLoR {
        TimerUnit1LoadLoR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - timer unit1 load low 32 bit"]
    #[inline(always)]
    pub fn timer_unit1_load_lo(&mut self) -> TimerUnit1LoadLoW<'_, Unit1LoadLoSpec> {
        TimerUnit1LoadLoW::new(self, 0)
    }
}
#[doc = "SYSTIMER_UNIT1_LOAD_LO.\n\nYou can [`read`](crate::Reg::read) this register and get [`unit1_load_lo::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`unit1_load_lo::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Unit1LoadLoSpec;
impl crate::RegisterSpec for Unit1LoadLoSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`unit1_load_lo::R`](R) reader structure"]
impl crate::Readable for Unit1LoadLoSpec {}
#[doc = "`write(|w| ..)` method takes [`unit1_load_lo::W`](W) writer structure"]
impl crate::Writable for Unit1LoadLoSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets UNIT1_LOAD_LO to value 0"]
impl crate::Resettable for Unit1LoadLoSpec {}
