#[doc = "Register `UNIT1_OP` reader"]
pub type R = crate::R<Unit1OpSpec>;
#[doc = "Register `UNIT1_OP` writer"]
pub type W = crate::W<Unit1OpSpec>;
#[doc = "Field `TIMER_UNIT1_VALUE_VALID` reader - timer value is sync and valid"]
pub type TimerUnit1ValueValidR = crate::BitReader;
#[doc = "Field `TIMER_UNIT1_UPDATE` writer - update timer unit1"]
pub type TimerUnit1UpdateW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 29 - timer value is sync and valid"]
    #[inline(always)]
    pub fn timer_unit1_value_valid(&self) -> TimerUnit1ValueValidR {
        TimerUnit1ValueValidR::new(((self.bits >> 29) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 30 - update timer unit1"]
    #[inline(always)]
    pub fn timer_unit1_update(&mut self) -> TimerUnit1UpdateW<'_, Unit1OpSpec> {
        TimerUnit1UpdateW::new(self, 30)
    }
}
#[doc = "SYSTIMER_UNIT1_OP.\n\nYou can [`read`](crate::Reg::read) this register and get [`unit1_op::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`unit1_op::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Unit1OpSpec;
impl crate::RegisterSpec for Unit1OpSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`unit1_op::R`](R) reader structure"]
impl crate::Readable for Unit1OpSpec {}
#[doc = "`write(|w| ..)` method takes [`unit1_op::W`](W) writer structure"]
impl crate::Writable for Unit1OpSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets UNIT1_OP to value 0"]
impl crate::Resettable for Unit1OpSpec {}
