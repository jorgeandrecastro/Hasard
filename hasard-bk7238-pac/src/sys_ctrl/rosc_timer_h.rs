#[doc = "Register `rosc_timer_h` reader"]
pub type R = crate::R<RoscTimerHSpec>;
#[doc = "Register `rosc_timer_h` writer"]
pub type W = crate::W<RoscTimerHSpec>;
#[doc = "Field `rosc_timer_h_period` reader - "]
pub type RoscTimerHPeriodR = crate::FieldReader<u16>;
#[doc = "Field `rosc_timer_h_period` writer - "]
pub type RoscTimerHPeriodW<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
impl R {
    #[doc = "Bits 0:15"]
    #[inline(always)]
    pub fn rosc_timer_h_period(&self) -> RoscTimerHPeriodR {
        RoscTimerHPeriodR::new((self.bits & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15"]
    #[inline(always)]
    pub fn rosc_timer_h_period(&mut self) -> RoscTimerHPeriodW<'_, RoscTimerHSpec> {
        RoscTimerHPeriodW::new(self, 0)
    }
}
#[doc = "rosc_timer_h register\n\nYou can [`read`](crate::Reg::read) this register and get [`rosc_timer_h::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rosc_timer_h::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RoscTimerHSpec;
impl crate::RegisterSpec for RoscTimerHSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rosc_timer_h::R`](R) reader structure"]
impl crate::Readable for RoscTimerHSpec {}
#[doc = "`write(|w| ..)` method takes [`rosc_timer_h::W`](W) writer structure"]
impl crate::Writable for RoscTimerHSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets rosc_timer_h to value 0"]
impl crate::Resettable for RoscTimerHSpec {}
