#[doc = "Register `UNIT1_VALUE_HI` reader"]
pub type R = crate::R<Unit1ValueHiSpec>;
#[doc = "Field `TIMER_UNIT1_VALUE_HI` reader - timer read value high 32bit"]
pub type TimerUnit1ValueHiR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:19 - timer read value high 32bit"]
    #[inline(always)]
    pub fn timer_unit1_value_hi(&self) -> TimerUnit1ValueHiR {
        TimerUnit1ValueHiR::new(self.bits & 0x000f_ffff)
    }
}
#[doc = "SYSTIMER_UNIT1_VALUE_HI.\n\nYou can [`read`](crate::Reg::read) this register and get [`unit1_value_hi::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Unit1ValueHiSpec;
impl crate::RegisterSpec for Unit1ValueHiSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`unit1_value_hi::R`](R) reader structure"]
impl crate::Readable for Unit1ValueHiSpec {}
#[doc = "`reset()` method sets UNIT1_VALUE_HI to value 0"]
impl crate::Resettable for Unit1ValueHiSpec {}
