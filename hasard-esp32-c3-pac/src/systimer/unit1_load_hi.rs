#[doc = "Register `UNIT1_LOAD_HI` reader"]
pub type R = crate::R<Unit1LoadHiSpec>;
#[doc = "Register `UNIT1_LOAD_HI` writer"]
pub type W = crate::W<Unit1LoadHiSpec>;
#[doc = "Field `TIMER_UNIT1_LOAD_HI` reader - timer unit1 load high 32 bit"]
pub type TimerUnit1LoadHiR = crate::FieldReader<u32>;
#[doc = "Field `TIMER_UNIT1_LOAD_HI` writer - timer unit1 load high 32 bit"]
pub type TimerUnit1LoadHiW<'a, REG> = crate::FieldWriter<'a, REG, 20, u32>;
impl R {
    #[doc = "Bits 0:19 - timer unit1 load high 32 bit"]
    #[inline(always)]
    pub fn timer_unit1_load_hi(&self) -> TimerUnit1LoadHiR {
        TimerUnit1LoadHiR::new(self.bits & 0x000f_ffff)
    }
}
impl W {
    #[doc = "Bits 0:19 - timer unit1 load high 32 bit"]
    #[inline(always)]
    pub fn timer_unit1_load_hi(&mut self) -> TimerUnit1LoadHiW<'_, Unit1LoadHiSpec> {
        TimerUnit1LoadHiW::new(self, 0)
    }
}
#[doc = "SYSTIMER_UNIT1_LOAD_HI.\n\nYou can [`read`](crate::Reg::read) this register and get [`unit1_load_hi::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`unit1_load_hi::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Unit1LoadHiSpec;
impl crate::RegisterSpec for Unit1LoadHiSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`unit1_load_hi::R`](R) reader structure"]
impl crate::Readable for Unit1LoadHiSpec {}
#[doc = "`write(|w| ..)` method takes [`unit1_load_hi::W`](W) writer structure"]
impl crate::Writable for Unit1LoadHiSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets UNIT1_LOAD_HI to value 0"]
impl crate::Resettable for Unit1LoadHiSpec {}
