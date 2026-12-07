#[doc = "Register `timer_wmr` reader"]
pub type R = crate::R<TimerWmrSpec>;
#[doc = "Register `timer_wmr` writer"]
pub type W = crate::W<TimerWmrSpec>;
#[doc = "Field `timer_wmr` reader - "]
pub type TimerWmrR = crate::FieldReader<u16>;
#[doc = "Field `timer_wmr` writer - "]
pub type TimerWmrW<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
#[doc = "Field `timer_wdt_align` reader - "]
pub type TimerWdtAlignR = crate::BitReader;
#[doc = "Field `timer_wdt_align` writer - "]
pub type TimerWdtAlignW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:15"]
    #[inline(always)]
    pub fn timer_wmr(&self) -> TimerWmrR {
        TimerWmrR::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn timer_wdt_align(&self) -> TimerWdtAlignR {
        TimerWdtAlignR::new(((self.bits >> 16) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:15"]
    #[inline(always)]
    pub fn timer_wmr(&mut self) -> TimerWmrW<'_, TimerWmrSpec> {
        TimerWmrW::new(self, 0)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn timer_wdt_align(&mut self) -> TimerWdtAlignW<'_, TimerWmrSpec> {
        TimerWdtAlignW::new(self, 16)
    }
}
#[doc = "timer_wmr (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`timer_wmr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer_wmr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TimerWmrSpec;
impl crate::RegisterSpec for TimerWmrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`timer_wmr::R`](R) reader structure"]
impl crate::Readable for TimerWmrSpec {}
#[doc = "`write(|w| ..)` method takes [`timer_wmr::W`](W) writer structure"]
impl crate::Writable for TimerWmrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets timer_wmr to value 0"]
impl crate::Resettable for TimerWmrSpec {}
