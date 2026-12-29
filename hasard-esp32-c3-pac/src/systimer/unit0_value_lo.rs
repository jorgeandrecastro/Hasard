#[doc = "Register `UNIT0_VALUE_LO` reader"]
pub type R = crate::R<Unit0ValueLoSpec>;
#[doc = "Field `TIMER_UNIT0_VALUE_LO` reader - timer read value low 32bit"]
pub type TimerUnit0ValueLoR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - timer read value low 32bit"]
    #[inline(always)]
    pub fn timer_unit0_value_lo(&self) -> TimerUnit0ValueLoR {
        TimerUnit0ValueLoR::new(self.bits)
    }
}
#[doc = "SYSTIMER_UNIT0_VALUE_LO.\n\nYou can [`read`](crate::Reg::read) this register and get [`unit0_value_lo::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Unit0ValueLoSpec;
impl crate::RegisterSpec for Unit0ValueLoSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`unit0_value_lo::R`](R) reader structure"]
impl crate::Readable for Unit0ValueLoSpec {}
#[doc = "`reset()` method sets UNIT0_VALUE_LO to value 0"]
impl crate::Resettable for Unit0ValueLoSpec {}
