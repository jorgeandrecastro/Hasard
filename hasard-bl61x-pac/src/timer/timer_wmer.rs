#[doc = "Register `timer_wmer` reader"]
pub type R = crate::R<TimerWmerSpec>;
#[doc = "Register `timer_wmer` writer"]
pub type W = crate::W<TimerWmerSpec>;
#[doc = "Field `timer_we` reader - "]
pub type TimerWeR = crate::BitReader;
#[doc = "Field `timer_we` writer - "]
pub type TimerWeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `timer_wrie` reader - "]
pub type TimerWrieR = crate::BitReader;
#[doc = "Field `timer_wrie` writer - "]
pub type TimerWrieW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn timer_we(&self) -> TimerWeR {
        TimerWeR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn timer_wrie(&self) -> TimerWrieR {
        TimerWrieR::new(((self.bits >> 1) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn timer_we(&mut self) -> TimerWeW<'_, TimerWmerSpec> {
        TimerWeW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn timer_wrie(&mut self) -> TimerWrieW<'_, TimerWmerSpec> {
        TimerWrieW::new(self, 1)
    }
}
#[doc = "timer_wmer (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`timer_wmer::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer_wmer::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TimerWmerSpec;
impl crate::RegisterSpec for TimerWmerSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`timer_wmer::R`](R) reader structure"]
impl crate::Readable for TimerWmerSpec {}
#[doc = "`write(|w| ..)` method takes [`timer_wmer::W`](W) writer structure"]
impl crate::Writable for TimerWmerSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets timer_wmer to value 0"]
impl crate::Resettable for TimerWmerSpec {}
