#[doc = "Register `TARGET1_LO` reader"]
pub type R = crate::R<Target1LoSpec>;
#[doc = "Register `TARGET1_LO` writer"]
pub type W = crate::W<Target1LoSpec>;
#[doc = "Field `TIMER_TARGET1_LO` reader - timer taget1 low 32 bit"]
pub type TimerTarget1LoR = crate::FieldReader<u32>;
#[doc = "Field `TIMER_TARGET1_LO` writer - timer taget1 low 32 bit"]
pub type TimerTarget1LoW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - timer taget1 low 32 bit"]
    #[inline(always)]
    pub fn timer_target1_lo(&self) -> TimerTarget1LoR {
        TimerTarget1LoR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - timer taget1 low 32 bit"]
    #[inline(always)]
    pub fn timer_target1_lo(&mut self) -> TimerTarget1LoW<'_, Target1LoSpec> {
        TimerTarget1LoW::new(self, 0)
    }
}
#[doc = "SYSTIMER_TARGET1_LO.\n\nYou can [`read`](crate::Reg::read) this register and get [`target1_lo::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`target1_lo::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Target1LoSpec;
impl crate::RegisterSpec for Target1LoSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`target1_lo::R`](R) reader structure"]
impl crate::Readable for Target1LoSpec {}
#[doc = "`write(|w| ..)` method takes [`target1_lo::W`](W) writer structure"]
impl crate::Writable for Target1LoSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets TARGET1_LO to value 0"]
impl crate::Resettable for Target1LoSpec {}
