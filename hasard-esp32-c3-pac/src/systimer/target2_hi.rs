#[doc = "Register `TARGET2_HI` reader"]
pub type R = crate::R<Target2HiSpec>;
#[doc = "Register `TARGET2_HI` writer"]
pub type W = crate::W<Target2HiSpec>;
#[doc = "Field `TIMER_TARGET2_HI` reader - timer taget2 high 32 bit"]
pub type TimerTarget2HiR = crate::FieldReader<u32>;
#[doc = "Field `TIMER_TARGET2_HI` writer - timer taget2 high 32 bit"]
pub type TimerTarget2HiW<'a, REG> = crate::FieldWriter<'a, REG, 20, u32>;
impl R {
    #[doc = "Bits 0:19 - timer taget2 high 32 bit"]
    #[inline(always)]
    pub fn timer_target2_hi(&self) -> TimerTarget2HiR {
        TimerTarget2HiR::new(self.bits & 0x000f_ffff)
    }
}
impl W {
    #[doc = "Bits 0:19 - timer taget2 high 32 bit"]
    #[inline(always)]
    pub fn timer_target2_hi(&mut self) -> TimerTarget2HiW<'_, Target2HiSpec> {
        TimerTarget2HiW::new(self, 0)
    }
}
#[doc = "SYSTIMER_TARGET2_HI.\n\nYou can [`read`](crate::Reg::read) this register and get [`target2_hi::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`target2_hi::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Target2HiSpec;
impl crate::RegisterSpec for Target2HiSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`target2_hi::R`](R) reader structure"]
impl crate::Readable for Target2HiSpec {}
#[doc = "`write(|w| ..)` method takes [`target2_hi::W`](W) writer structure"]
impl crate::Writable for Target2HiSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets TARGET2_HI to value 0"]
impl crate::Resettable for Target2HiSpec {}
