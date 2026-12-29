#[doc = "Register `UNIT0_LOAD_HI` reader"]
pub type R = crate::R<Unit0LoadHiSpec>;
#[doc = "Register `UNIT0_LOAD_HI` writer"]
pub type W = crate::W<Unit0LoadHiSpec>;
#[doc = "Field `TIMER_UNIT0_LOAD_HI` reader - timer unit0 load high 32 bit"]
pub type TimerUnit0LoadHiR = crate::FieldReader<u32>;
#[doc = "Field `TIMER_UNIT0_LOAD_HI` writer - timer unit0 load high 32 bit"]
pub type TimerUnit0LoadHiW<'a, REG> = crate::FieldWriter<'a, REG, 20, u32>;
impl R {
    #[doc = "Bits 0:19 - timer unit0 load high 32 bit"]
    #[inline(always)]
    pub fn timer_unit0_load_hi(&self) -> TimerUnit0LoadHiR {
        TimerUnit0LoadHiR::new(self.bits & 0x000f_ffff)
    }
}
impl W {
    #[doc = "Bits 0:19 - timer unit0 load high 32 bit"]
    #[inline(always)]
    pub fn timer_unit0_load_hi(&mut self) -> TimerUnit0LoadHiW<'_, Unit0LoadHiSpec> {
        TimerUnit0LoadHiW::new(self, 0)
    }
}
#[doc = "SYSTIMER_UNIT0_LOAD_HI.\n\nYou can [`read`](crate::Reg::read) this register and get [`unit0_load_hi::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`unit0_load_hi::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Unit0LoadHiSpec;
impl crate::RegisterSpec for Unit0LoadHiSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`unit0_load_hi::R`](R) reader structure"]
impl crate::Readable for Unit0LoadHiSpec {}
#[doc = "`write(|w| ..)` method takes [`unit0_load_hi::W`](W) writer structure"]
impl crate::Writable for Unit0LoadHiSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets UNIT0_LOAD_HI to value 0"]
impl crate::Resettable for Unit0LoadHiSpec {}
