#[doc = "Register `timer_tsr0` reader"]
pub type R = crate::R<TimerTsr0Spec>;
#[doc = "Register `timer_tsr0` writer"]
pub type W = crate::W<TimerTsr0Spec>;
#[doc = "Field `timer_tsr0_0` reader - "]
pub type TimerTsr0_0R = crate::BitReader;
#[doc = "Field `timer_tsr0_0` writer - "]
pub type TimerTsr0_0W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `timer_tsr0_1` reader - "]
pub type TimerTsr0_1R = crate::BitReader;
#[doc = "Field `timer_tsr0_1` writer - "]
pub type TimerTsr0_1W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `timer_tsr0_2` reader - "]
pub type TimerTsr0_2R = crate::BitReader;
#[doc = "Field `timer_tsr0_2` writer - "]
pub type TimerTsr0_2W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn timer_tsr0_0(&self) -> TimerTsr0_0R {
        TimerTsr0_0R::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn timer_tsr0_1(&self) -> TimerTsr0_1R {
        TimerTsr0_1R::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn timer_tsr0_2(&self) -> TimerTsr0_2R {
        TimerTsr0_2R::new(((self.bits >> 2) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn timer_tsr0_0(&mut self) -> TimerTsr0_0W<'_, TimerTsr0Spec> {
        TimerTsr0_0W::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn timer_tsr0_1(&mut self) -> TimerTsr0_1W<'_, TimerTsr0Spec> {
        TimerTsr0_1W::new(self, 1)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn timer_tsr0_2(&mut self) -> TimerTsr0_2W<'_, TimerTsr0Spec> {
        TimerTsr0_2W::new(self, 2)
    }
}
#[doc = "timer_tsr0 (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`timer_tsr0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer_tsr0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TimerTsr0Spec;
impl crate::RegisterSpec for TimerTsr0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`timer_tsr0::R`](R) reader structure"]
impl crate::Readable for TimerTsr0Spec {}
#[doc = "`write(|w| ..)` method takes [`timer_tsr0::W`](W) writer structure"]
impl crate::Writable for TimerTsr0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets timer_tsr0 to value 0"]
impl crate::Resettable for TimerTsr0Spec {}
