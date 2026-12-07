#[doc = "Register `timer_tcdr` reader"]
pub type R = crate::R<TimerTcdrSpec>;
#[doc = "Register `timer_tcdr` writer"]
pub type W = crate::W<TimerTcdrSpec>;
#[doc = "Field `timer_tcdr0` reader - "]
pub type TimerTcdr0R = crate::FieldReader;
#[doc = "Field `timer_tcdr0` writer - "]
pub type TimerTcdr0W<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `timer_tcdr1` reader - "]
pub type TimerTcdr1R = crate::FieldReader;
#[doc = "Field `timer_tcdr1` writer - "]
pub type TimerTcdr1W<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `timer_wcdr` reader - "]
pub type TimerWcdrR = crate::FieldReader;
#[doc = "Field `timer_wcdr` writer - "]
pub type TimerWcdrW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
impl R {
    #[doc = "Bits 8:15"]
    #[inline(always)]
    pub fn timer_tcdr0(&self) -> TimerTcdr0R {
        TimerTcdr0R::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:23"]
    #[inline(always)]
    pub fn timer_tcdr1(&self) -> TimerTcdr1R {
        TimerTcdr1R::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bits 24:31"]
    #[inline(always)]
    pub fn timer_wcdr(&self) -> TimerWcdrR {
        TimerWcdrR::new(((self.bits >> 24) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 8:15"]
    #[inline(always)]
    pub fn timer_tcdr0(&mut self) -> TimerTcdr0W<'_, TimerTcdrSpec> {
        TimerTcdr0W::new(self, 8)
    }
    #[doc = "Bits 16:23"]
    #[inline(always)]
    pub fn timer_tcdr1(&mut self) -> TimerTcdr1W<'_, TimerTcdrSpec> {
        TimerTcdr1W::new(self, 16)
    }
    #[doc = "Bits 24:31"]
    #[inline(always)]
    pub fn timer_wcdr(&mut self) -> TimerWcdrW<'_, TimerTcdrSpec> {
        TimerWcdrW::new(self, 24)
    }
}
#[doc = "timer_tcdr (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`timer_tcdr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer_tcdr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TimerTcdrSpec;
impl crate::RegisterSpec for TimerTcdrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`timer_tcdr::R`](R) reader structure"]
impl crate::Readable for TimerTcdrSpec {}
#[doc = "`write(|w| ..)` method takes [`timer_tcdr::W`](W) writer structure"]
impl crate::Writable for TimerTcdrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets timer_tcdr to value 0"]
impl crate::Resettable for TimerTcdrSpec {}
