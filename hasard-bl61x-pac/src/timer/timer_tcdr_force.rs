#[doc = "Register `timer_tcdr_force` reader"]
pub type R = crate::R<TimerTcdrForceSpec>;
#[doc = "Register `timer_tcdr_force` writer"]
pub type W = crate::W<TimerTcdrForceSpec>;
#[doc = "Field `timer_tcdr0_force` reader - "]
pub type TimerTcdr0ForceR = crate::BitReader;
#[doc = "Field `timer_tcdr0_force` writer - "]
pub type TimerTcdr0ForceW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `timer_tcdr1_force` reader - "]
pub type TimerTcdr1ForceR = crate::BitReader;
#[doc = "Field `timer_tcdr1_force` writer - "]
pub type TimerTcdr1ForceW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `timer_wcdr_force` reader - "]
pub type TimerWcdrForceR = crate::BitReader;
#[doc = "Field `timer_wcdr_force` writer - "]
pub type TimerWcdrForceW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn timer_tcdr0_force(&self) -> TimerTcdr0ForceR {
        TimerTcdr0ForceR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn timer_tcdr1_force(&self) -> TimerTcdr1ForceR {
        TimerTcdr1ForceR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn timer_wcdr_force(&self) -> TimerWcdrForceR {
        TimerWcdrForceR::new(((self.bits >> 4) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn timer_tcdr0_force(&mut self) -> TimerTcdr0ForceW<'_, TimerTcdrForceSpec> {
        TimerTcdr0ForceW::new(self, 1)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn timer_tcdr1_force(&mut self) -> TimerTcdr1ForceW<'_, TimerTcdrForceSpec> {
        TimerTcdr1ForceW::new(self, 2)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn timer_wcdr_force(&mut self) -> TimerWcdrForceW<'_, TimerTcdrForceSpec> {
        TimerWcdrForceW::new(self, 4)
    }
}
#[doc = "timer_tcdr_force (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`timer_tcdr_force::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer_tcdr_force::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TimerTcdrForceSpec;
impl crate::RegisterSpec for TimerTcdrForceSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`timer_tcdr_force::R`](R) reader structure"]
impl crate::Readable for TimerTcdrForceSpec {}
#[doc = "`write(|w| ..)` method takes [`timer_tcdr_force::W`](W) writer structure"]
impl crate::Writable for TimerTcdrForceSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets timer_tcdr_force to value 0"]
impl crate::Resettable for TimerTcdrForceSpec {}
