#[doc = "Register `timer_wsar` reader"]
pub type R = crate::R<TimerWsarSpec>;
#[doc = "Register `timer_wsar` writer"]
pub type W = crate::W<TimerWsarSpec>;
#[doc = "Field `timer_wsar` reader - "]
pub type TimerWsarR = crate::FieldReader<u16>;
#[doc = "Field `timer_wsar` writer - "]
pub type TimerWsarW<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
impl R {
    #[doc = "Bits 0:15"]
    #[inline(always)]
    pub fn timer_wsar(&self) -> TimerWsarR {
        TimerWsarR::new((self.bits & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15"]
    #[inline(always)]
    pub fn timer_wsar(&mut self) -> TimerWsarW<'_, TimerWsarSpec> {
        TimerWsarW::new(self, 0)
    }
}
#[doc = "timer_wsar (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`timer_wsar::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer_wsar::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TimerWsarSpec;
impl crate::RegisterSpec for TimerWsarSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`timer_wsar::R`](R) reader structure"]
impl crate::Readable for TimerWsarSpec {}
#[doc = "`write(|w| ..)` method takes [`timer_wsar::W`](W) writer structure"]
impl crate::Writable for TimerWsarSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets timer_wsar to value 0"]
impl crate::Resettable for TimerWsarSpec {}
