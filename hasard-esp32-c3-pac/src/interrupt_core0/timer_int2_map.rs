#[doc = "Register `TIMER_INT2_MAP` reader"]
pub type R = crate::R<TimerInt2MapSpec>;
#[doc = "Register `TIMER_INT2_MAP` writer"]
pub type W = crate::W<TimerInt2MapSpec>;
#[doc = "Field `TIMER_INT2_MAP` reader - reg_core0_timer_int2_map"]
pub type TimerInt2MapR = crate::FieldReader;
#[doc = "Field `TIMER_INT2_MAP` writer - reg_core0_timer_int2_map"]
pub type TimerInt2MapW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
impl R {
    #[doc = "Bits 0:4 - reg_core0_timer_int2_map"]
    #[inline(always)]
    pub fn timer_int2_map(&self) -> TimerInt2MapR {
        TimerInt2MapR::new((self.bits & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:4 - reg_core0_timer_int2_map"]
    #[inline(always)]
    pub fn timer_int2_map(&mut self) -> TimerInt2MapW<'_, TimerInt2MapSpec> {
        TimerInt2MapW::new(self, 0)
    }
}
#[doc = "timer2 intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`timer_int2_map::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer_int2_map::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TimerInt2MapSpec;
impl crate::RegisterSpec for TimerInt2MapSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`timer_int2_map::R`](R) reader structure"]
impl crate::Readable for TimerInt2MapSpec {}
#[doc = "`write(|w| ..)` method takes [`timer_int2_map::W`](W) writer structure"]
impl crate::Writable for TimerInt2MapSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets TIMER_INT2_MAP to value 0"]
impl crate::Resettable for TimerInt2MapSpec {}
