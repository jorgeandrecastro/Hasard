#[doc = "Register `timer_tsr1` reader"]
pub type R = crate::R<TimerTsr1Spec>;
#[doc = "Register `timer_tsr1` writer"]
pub type W = crate::W<TimerTsr1Spec>;
#[doc = "Field `timer_tsr1_0` reader - "]
pub type TimerTsr1_0R = crate::BitReader;
#[doc = "Field `timer_tsr1_0` writer - "]
pub type TimerTsr1_0W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `timer_tsr1_1` reader - "]
pub type TimerTsr1_1R = crate::BitReader;
#[doc = "Field `timer_tsr1_1` writer - "]
pub type TimerTsr1_1W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `timer_tsr1_2` reader - "]
pub type TimerTsr1_2R = crate::BitReader;
#[doc = "Field `timer_tsr1_2` writer - "]
pub type TimerTsr1_2W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn timer_tsr1_0(&self) -> TimerTsr1_0R {
        TimerTsr1_0R::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn timer_tsr1_1(&self) -> TimerTsr1_1R {
        TimerTsr1_1R::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn timer_tsr1_2(&self) -> TimerTsr1_2R {
        TimerTsr1_2R::new(((self.bits >> 2) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn timer_tsr1_0(&mut self) -> TimerTsr1_0W<'_, TimerTsr1Spec> {
        TimerTsr1_0W::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn timer_tsr1_1(&mut self) -> TimerTsr1_1W<'_, TimerTsr1Spec> {
        TimerTsr1_1W::new(self, 1)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn timer_tsr1_2(&mut self) -> TimerTsr1_2W<'_, TimerTsr1Spec> {
        TimerTsr1_2W::new(self, 2)
    }
}
#[doc = "timer_tsr1 (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`timer_tsr1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer_tsr1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TimerTsr1Spec;
impl crate::RegisterSpec for TimerTsr1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`timer_tsr1::R`](R) reader structure"]
impl crate::Readable for TimerTsr1Spec {}
#[doc = "`write(|w| ..)` method takes [`timer_tsr1::W`](W) writer structure"]
impl crate::Writable for TimerTsr1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets timer_tsr1 to value 0"]
impl crate::Resettable for TimerTsr1Spec {}
