#[doc = "Register `TARGET1_HI` reader"]
pub type R = crate::R<Target1HiSpec>;
#[doc = "Register `TARGET1_HI` writer"]
pub type W = crate::W<Target1HiSpec>;
#[doc = "Field `TIMER_TARGET1_HI` reader - timer taget1 high 32 bit"]
pub type TimerTarget1HiR = crate::FieldReader<u32>;
#[doc = "Field `TIMER_TARGET1_HI` writer - timer taget1 high 32 bit"]
pub type TimerTarget1HiW<'a, REG> = crate::FieldWriter<'a, REG, 20, u32>;
impl R {
    #[doc = "Bits 0:19 - timer taget1 high 32 bit"]
    #[inline(always)]
    pub fn timer_target1_hi(&self) -> TimerTarget1HiR {
        TimerTarget1HiR::new(self.bits & 0x000f_ffff)
    }
}
impl W {
    #[doc = "Bits 0:19 - timer taget1 high 32 bit"]
    #[inline(always)]
    pub fn timer_target1_hi(&mut self) -> TimerTarget1HiW<'_, Target1HiSpec> {
        TimerTarget1HiW::new(self, 0)
    }
}
#[doc = "SYSTIMER_TARGET1_HI.\n\nYou can [`read`](crate::Reg::read) this register and get [`target1_hi::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`target1_hi::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Target1HiSpec;
impl crate::RegisterSpec for Target1HiSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`target1_hi::R`](R) reader structure"]
impl crate::Readable for Target1HiSpec {}
#[doc = "`write(|w| ..)` method takes [`target1_hi::W`](W) writer structure"]
impl crate::Writable for Target1HiSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets TARGET1_HI to value 0"]
impl crate::Resettable for Target1HiSpec {}
