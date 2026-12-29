#[doc = "Register `UNIT1_VALUE_LO` reader"]
pub type R = crate::R<Unit1ValueLoSpec>;
#[doc = "Field `TIMER_UNIT1_VALUE_LO` reader - timer read value low 32bit"]
pub type TimerUnit1ValueLoR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - timer read value low 32bit"]
    #[inline(always)]
    pub fn timer_unit1_value_lo(&self) -> TimerUnit1ValueLoR {
        TimerUnit1ValueLoR::new(self.bits)
    }
}
#[doc = "SYSTIMER_UNIT1_VALUE_LO.\n\nYou can [`read`](crate::Reg::read) this register and get [`unit1_value_lo::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Unit1ValueLoSpec;
impl crate::RegisterSpec for Unit1ValueLoSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`unit1_value_lo::R`](R) reader structure"]
impl crate::Readable for Unit1ValueLoSpec {}
#[doc = "`reset()` method sets UNIT1_VALUE_LO to value 0"]
impl crate::Resettable for Unit1ValueLoSpec {}
