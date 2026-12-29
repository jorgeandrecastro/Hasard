#[doc = "Register `UNIT0_OP` reader"]
pub type R = crate::R<Unit0OpSpec>;
#[doc = "Register `UNIT0_OP` writer"]
pub type W = crate::W<Unit0OpSpec>;
#[doc = "Field `TIMER_UNIT0_VALUE_VALID` reader - reg_timer_unit0_value_valid"]
pub type TimerUnit0ValueValidR = crate::BitReader;
#[doc = "Field `TIMER_UNIT0_UPDATE` writer - update timer_unit0"]
pub type TimerUnit0UpdateW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 29 - reg_timer_unit0_value_valid"]
    #[inline(always)]
    pub fn timer_unit0_value_valid(&self) -> TimerUnit0ValueValidR {
        TimerUnit0ValueValidR::new(((self.bits >> 29) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 30 - update timer_unit0"]
    #[inline(always)]
    pub fn timer_unit0_update(&mut self) -> TimerUnit0UpdateW<'_, Unit0OpSpec> {
        TimerUnit0UpdateW::new(self, 30)
    }
}
#[doc = "SYSTIMER_UNIT0_OP.\n\nYou can [`read`](crate::Reg::read) this register and get [`unit0_op::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`unit0_op::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Unit0OpSpec;
impl crate::RegisterSpec for Unit0OpSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`unit0_op::R`](R) reader structure"]
impl crate::Readable for Unit0OpSpec {}
#[doc = "`write(|w| ..)` method takes [`unit0_op::W`](W) writer structure"]
impl crate::Writable for Unit0OpSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets UNIT0_OP to value 0"]
impl crate::Resettable for Unit0OpSpec {}
