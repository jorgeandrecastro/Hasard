#[doc = "Register `TARGET2_LO` reader"]
pub type R = crate::R<Target2LoSpec>;
#[doc = "Register `TARGET2_LO` writer"]
pub type W = crate::W<Target2LoSpec>;
#[doc = "Field `TIMER_TARGET2_LO` reader - timer taget2 low 32 bit"]
pub type TimerTarget2LoR = crate::FieldReader<u32>;
#[doc = "Field `TIMER_TARGET2_LO` writer - timer taget2 low 32 bit"]
pub type TimerTarget2LoW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - timer taget2 low 32 bit"]
    #[inline(always)]
    pub fn timer_target2_lo(&self) -> TimerTarget2LoR {
        TimerTarget2LoR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - timer taget2 low 32 bit"]
    #[inline(always)]
    pub fn timer_target2_lo(&mut self) -> TimerTarget2LoW<'_, Target2LoSpec> {
        TimerTarget2LoW::new(self, 0)
    }
}
#[doc = "SYSTIMER_TARGET2_LO.\n\nYou can [`read`](crate::Reg::read) this register and get [`target2_lo::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`target2_lo::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Target2LoSpec;
impl crate::RegisterSpec for Target2LoSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`target2_lo::R`](R) reader structure"]
impl crate::Readable for Target2LoSpec {}
#[doc = "`write(|w| ..)` method takes [`target2_lo::W`](W) writer structure"]
impl crate::Writable for Target2LoSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets TARGET2_LO to value 0"]
impl crate::Resettable for Target2LoSpec {}
