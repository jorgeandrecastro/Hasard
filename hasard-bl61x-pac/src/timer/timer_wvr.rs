#[doc = "Register `timer_wvr` reader"]
pub type R = crate::R<TimerWvrSpec>;
#[doc = "Register `timer_wvr` writer"]
pub type W = crate::W<TimerWvrSpec>;
#[doc = "Field `timer_wdt_cnt` reader - "]
pub type TimerWdtCntR = crate::FieldReader<u16>;
#[doc = "Field `timer_wdt_cnt` writer - "]
pub type TimerWdtCntW<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
impl R {
    #[doc = "Bits 0:15"]
    #[inline(always)]
    pub fn timer_wdt_cnt(&self) -> TimerWdtCntR {
        TimerWdtCntR::new((self.bits & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15"]
    #[inline(always)]
    pub fn timer_wdt_cnt(&mut self) -> TimerWdtCntW<'_, TimerWvrSpec> {
        TimerWdtCntW::new(self, 0)
    }
}
#[doc = "timer_wvr (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`timer_wvr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer_wvr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TimerWvrSpec;
impl crate::RegisterSpec for TimerWvrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`timer_wvr::R`](R) reader structure"]
impl crate::Readable for TimerWvrSpec {}
#[doc = "`write(|w| ..)` method takes [`timer_wvr::W`](W) writer structure"]
impl crate::Writable for TimerWvrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets timer_wvr to value 0"]
impl crate::Resettable for TimerWvrSpec {}
