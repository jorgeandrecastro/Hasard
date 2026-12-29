#[doc = "Register `UNIT0_VALUE_HI` reader"]
pub type R = crate::R<Unit0ValueHiSpec>;
#[doc = "Field `TIMER_UNIT0_VALUE_HI` reader - timer read value high 32bit"]
pub type TimerUnit0ValueHiR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:19 - timer read value high 32bit"]
    #[inline(always)]
    pub fn timer_unit0_value_hi(&self) -> TimerUnit0ValueHiR {
        TimerUnit0ValueHiR::new(self.bits & 0x000f_ffff)
    }
}
#[doc = "SYSTIMER_UNIT0_VALUE_HI.\n\nYou can [`read`](crate::Reg::read) this register and get [`unit0_value_hi::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Unit0ValueHiSpec;
impl crate::RegisterSpec for Unit0ValueHiSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`unit0_value_hi::R`](R) reader structure"]
impl crate::Readable for Unit0ValueHiSpec {}
#[doc = "`reset()` method sets UNIT0_VALUE_HI to value 0"]
impl crate::Resettable for Unit0ValueHiSpec {}
