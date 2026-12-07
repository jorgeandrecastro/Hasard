#[doc = "Register `timer_wsr` reader"]
pub type R = crate::R<TimerWsrSpec>;
#[doc = "Register `timer_wsr` writer"]
pub type W = crate::W<TimerWsrSpec>;
#[doc = "Field `timer_wts` reader - "]
pub type TimerWtsR = crate::BitReader;
#[doc = "Field `timer_wts` writer - "]
pub type TimerWtsW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn timer_wts(&self) -> TimerWtsR {
        TimerWtsR::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn timer_wts(&mut self) -> TimerWtsW<'_, TimerWsrSpec> {
        TimerWtsW::new(self, 0)
    }
}
#[doc = "timer_wsr (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`timer_wsr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer_wsr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TimerWsrSpec;
impl crate::RegisterSpec for TimerWsrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`timer_wsr::R`](R) reader structure"]
impl crate::Readable for TimerWsrSpec {}
#[doc = "`write(|w| ..)` method takes [`timer_wsr::W`](W) writer structure"]
impl crate::Writable for TimerWsrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets timer_wsr to value 0"]
impl crate::Resettable for TimerWsrSpec {}
