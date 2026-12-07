#[doc = "Register `timer_tilr0` reader"]
pub type R = crate::R<TimerTilr0Spec>;
#[doc = "Register `timer_tilr0` writer"]
pub type W = crate::W<TimerTilr0Spec>;
#[doc = "Field `timer_tilr0_0` reader - "]
pub type TimerTilr0_0R = crate::BitReader;
#[doc = "Field `timer_tilr0_0` writer - "]
pub type TimerTilr0_0W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `timer_tilr0_1` reader - "]
pub type TimerTilr0_1R = crate::BitReader;
#[doc = "Field `timer_tilr0_1` writer - "]
pub type TimerTilr0_1W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `timer_tilr0_2` reader - "]
pub type TimerTilr0_2R = crate::BitReader;
#[doc = "Field `timer_tilr0_2` writer - "]
pub type TimerTilr0_2W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn timer_tilr0_0(&self) -> TimerTilr0_0R {
        TimerTilr0_0R::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn timer_tilr0_1(&self) -> TimerTilr0_1R {
        TimerTilr0_1R::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn timer_tilr0_2(&self) -> TimerTilr0_2R {
        TimerTilr0_2R::new(((self.bits >> 2) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn timer_tilr0_0(&mut self) -> TimerTilr0_0W<'_, TimerTilr0Spec> {
        TimerTilr0_0W::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn timer_tilr0_1(&mut self) -> TimerTilr0_1W<'_, TimerTilr0Spec> {
        TimerTilr0_1W::new(self, 1)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn timer_tilr0_2(&mut self) -> TimerTilr0_2W<'_, TimerTilr0Spec> {
        TimerTilr0_2W::new(self, 2)
    }
}
#[doc = "timer_tilr0 (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`timer_tilr0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer_tilr0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TimerTilr0Spec;
impl crate::RegisterSpec for TimerTilr0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`timer_tilr0::R`](R) reader structure"]
impl crate::Readable for TimerTilr0Spec {}
#[doc = "`write(|w| ..)` method takes [`timer_tilr0::W`](W) writer structure"]
impl crate::Writable for TimerTilr0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets timer_tilr0 to value 0"]
impl crate::Resettable for TimerTilr0Spec {}
