#[doc = "Register `TARGET0_HI` reader"]
pub type R = crate::R<Target0HiSpec>;
#[doc = "Register `TARGET0_HI` writer"]
pub type W = crate::W<Target0HiSpec>;
#[doc = "Field `TIMER_TARGET0_HI` reader - timer taget0 high 32 bit"]
pub type TimerTarget0HiR = crate::FieldReader<u32>;
#[doc = "Field `TIMER_TARGET0_HI` writer - timer taget0 high 32 bit"]
pub type TimerTarget0HiW<'a, REG> = crate::FieldWriter<'a, REG, 20, u32>;
impl R {
    #[doc = "Bits 0:19 - timer taget0 high 32 bit"]
    #[inline(always)]
    pub fn timer_target0_hi(&self) -> TimerTarget0HiR {
        TimerTarget0HiR::new(self.bits & 0x000f_ffff)
    }
}
impl W {
    #[doc = "Bits 0:19 - timer taget0 high 32 bit"]
    #[inline(always)]
    pub fn timer_target0_hi(&mut self) -> TimerTarget0HiW<'_, Target0HiSpec> {
        TimerTarget0HiW::new(self, 0)
    }
}
#[doc = "SYSTIMER_TARGET0_HI.\n\nYou can [`read`](crate::Reg::read) this register and get [`target0_hi::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`target0_hi::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Target0HiSpec;
impl crate::RegisterSpec for Target0HiSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`target0_hi::R`](R) reader structure"]
impl crate::Readable for Target0HiSpec {}
#[doc = "`write(|w| ..)` method takes [`target0_hi::W`](W) writer structure"]
impl crate::Writable for Target0HiSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets TARGET0_HI to value 0"]
impl crate::Resettable for Target0HiSpec {}
