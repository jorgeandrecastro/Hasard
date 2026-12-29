#[doc = "Register `TARGET0_LO` reader"]
pub type R = crate::R<Target0LoSpec>;
#[doc = "Register `TARGET0_LO` writer"]
pub type W = crate::W<Target0LoSpec>;
#[doc = "Field `TIMER_TARGET0_LO` reader - timer taget0 low 32 bit"]
pub type TimerTarget0LoR = crate::FieldReader<u32>;
#[doc = "Field `TIMER_TARGET0_LO` writer - timer taget0 low 32 bit"]
pub type TimerTarget0LoW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - timer taget0 low 32 bit"]
    #[inline(always)]
    pub fn timer_target0_lo(&self) -> TimerTarget0LoR {
        TimerTarget0LoR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - timer taget0 low 32 bit"]
    #[inline(always)]
    pub fn timer_target0_lo(&mut self) -> TimerTarget0LoW<'_, Target0LoSpec> {
        TimerTarget0LoW::new(self, 0)
    }
}
#[doc = "SYSTIMER_TARGET0_LO.\n\nYou can [`read`](crate::Reg::read) this register and get [`target0_lo::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`target0_lo::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Target0LoSpec;
impl crate::RegisterSpec for Target0LoSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`target0_lo::R`](R) reader structure"]
impl crate::Readable for Target0LoSpec {}
#[doc = "`write(|w| ..)` method takes [`target0_lo::W`](W) writer structure"]
impl crate::Writable for Target0LoSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets TARGET0_LO to value 0"]
impl crate::Resettable for Target0LoSpec {}
