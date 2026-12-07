#[doc = "Register `timer_wfar` reader"]
pub type R = crate::R<TimerWfarSpec>;
#[doc = "Register `timer_wfar` writer"]
pub type W = crate::W<TimerWfarSpec>;
#[doc = "Field `timer_wfar` reader - "]
pub type TimerWfarR = crate::FieldReader<u16>;
#[doc = "Field `timer_wfar` writer - "]
pub type TimerWfarW<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
impl R {
    #[doc = "Bits 0:15"]
    #[inline(always)]
    pub fn timer_wfar(&self) -> TimerWfarR {
        TimerWfarR::new((self.bits & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15"]
    #[inline(always)]
    pub fn timer_wfar(&mut self) -> TimerWfarW<'_, TimerWfarSpec> {
        TimerWfarW::new(self, 0)
    }
}
#[doc = "timer_wfar (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`timer_wfar::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer_wfar::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TimerWfarSpec;
impl crate::RegisterSpec for TimerWfarSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`timer_wfar::R`](R) reader structure"]
impl crate::Readable for TimerWfarSpec {}
#[doc = "`write(|w| ..)` method takes [`timer_wfar::W`](W) writer structure"]
impl crate::Writable for TimerWfarSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets timer_wfar to value 0"]
impl crate::Resettable for TimerWfarSpec {}
