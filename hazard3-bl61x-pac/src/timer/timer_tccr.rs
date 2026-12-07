#[doc = "Register `timer_tccr` reader"]
pub type R = crate::R<TimerTccrSpec>;
#[doc = "Register `timer_tccr` writer"]
pub type W = crate::W<TimerTccrSpec>;
#[doc = "Field `timer_cs_0` reader - "]
pub type TimerCs0R = crate::FieldReader;
#[doc = "Field `timer_cs_0` writer - "]
pub type TimerCs0W<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `timer_cs_1` reader - "]
pub type TimerCs1R = crate::FieldReader;
#[doc = "Field `timer_cs_1` writer - "]
pub type TimerCs1W<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `timer_cs_wdt` reader - "]
pub type TimerCsWdtR = crate::FieldReader;
#[doc = "Field `timer_cs_wdt` writer - "]
pub type TimerCsWdtW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `timer_id` reader - "]
pub type TimerIdR = crate::FieldReader;
#[doc = "Field `timer_id` writer - "]
pub type TimerIdW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
impl R {
    #[doc = "Bits 0:3"]
    #[inline(always)]
    pub fn timer_cs_0(&self) -> TimerCs0R {
        TimerCs0R::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:7"]
    #[inline(always)]
    pub fn timer_cs_1(&self) -> TimerCs1R {
        TimerCs1R::new(((self.bits >> 4) & 0x0f) as u8)
    }
    #[doc = "Bits 8:11"]
    #[inline(always)]
    pub fn timer_cs_wdt(&self) -> TimerCsWdtR {
        TimerCsWdtR::new(((self.bits >> 8) & 0x0f) as u8)
    }
    #[doc = "Bits 24:31"]
    #[inline(always)]
    pub fn timer_id(&self) -> TimerIdR {
        TimerIdR::new(((self.bits >> 24) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:3"]
    #[inline(always)]
    pub fn timer_cs_0(&mut self) -> TimerCs0W<'_, TimerTccrSpec> {
        TimerCs0W::new(self, 0)
    }
    #[doc = "Bits 4:7"]
    #[inline(always)]
    pub fn timer_cs_1(&mut self) -> TimerCs1W<'_, TimerTccrSpec> {
        TimerCs1W::new(self, 4)
    }
    #[doc = "Bits 8:11"]
    #[inline(always)]
    pub fn timer_cs_wdt(&mut self) -> TimerCsWdtW<'_, TimerTccrSpec> {
        TimerCsWdtW::new(self, 8)
    }
    #[doc = "Bits 24:31"]
    #[inline(always)]
    pub fn timer_id(&mut self) -> TimerIdW<'_, TimerTccrSpec> {
        TimerIdW::new(self, 24)
    }
}
#[doc = "timer_tccr (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`timer_tccr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer_tccr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TimerTccrSpec;
impl crate::RegisterSpec for TimerTccrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`timer_tccr::R`](R) reader structure"]
impl crate::Readable for TimerTccrSpec {}
#[doc = "`write(|w| ..)` method takes [`timer_tccr::W`](W) writer structure"]
impl crate::Writable for TimerTccrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets timer_tccr to value 0"]
impl crate::Resettable for TimerTccrSpec {}
