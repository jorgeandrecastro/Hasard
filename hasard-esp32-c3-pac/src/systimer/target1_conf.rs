#[doc = "Register `TARGET1_CONF` reader"]
pub type R = crate::R<Target1ConfSpec>;
#[doc = "Register `TARGET1_CONF` writer"]
pub type W = crate::W<Target1ConfSpec>;
#[doc = "Field `TARGET1_PERIOD` reader - target1 period"]
pub type Target1PeriodR = crate::FieldReader<u32>;
#[doc = "Field `TARGET1_PERIOD` writer - target1 period"]
pub type Target1PeriodW<'a, REG> = crate::FieldWriter<'a, REG, 26, u32>;
#[doc = "Field `TARGET1_PERIOD_MODE` reader - Set target1 to period mode"]
pub type Target1PeriodModeR = crate::BitReader;
#[doc = "Field `TARGET1_PERIOD_MODE` writer - Set target1 to period mode"]
pub type Target1PeriodModeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `TARGET1_TIMER_UNIT_SEL` reader - select which unit to compare"]
pub type Target1TimerUnitSelR = crate::BitReader;
#[doc = "Field `TARGET1_TIMER_UNIT_SEL` writer - select which unit to compare"]
pub type Target1TimerUnitSelW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:25 - target1 period"]
    #[inline(always)]
    pub fn target1_period(&self) -> Target1PeriodR {
        Target1PeriodR::new(self.bits & 0x03ff_ffff)
    }
    #[doc = "Bit 30 - Set target1 to period mode"]
    #[inline(always)]
    pub fn target1_period_mode(&self) -> Target1PeriodModeR {
        Target1PeriodModeR::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - select which unit to compare"]
    #[inline(always)]
    pub fn target1_timer_unit_sel(&self) -> Target1TimerUnitSelR {
        Target1TimerUnitSelR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:25 - target1 period"]
    #[inline(always)]
    pub fn target1_period(&mut self) -> Target1PeriodW<'_, Target1ConfSpec> {
        Target1PeriodW::new(self, 0)
    }
    #[doc = "Bit 30 - Set target1 to period mode"]
    #[inline(always)]
    pub fn target1_period_mode(&mut self) -> Target1PeriodModeW<'_, Target1ConfSpec> {
        Target1PeriodModeW::new(self, 30)
    }
    #[doc = "Bit 31 - select which unit to compare"]
    #[inline(always)]
    pub fn target1_timer_unit_sel(&mut self) -> Target1TimerUnitSelW<'_, Target1ConfSpec> {
        Target1TimerUnitSelW::new(self, 31)
    }
}
#[doc = "SYSTIMER_TARGET1_CONF.\n\nYou can [`read`](crate::Reg::read) this register and get [`target1_conf::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`target1_conf::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Target1ConfSpec;
impl crate::RegisterSpec for Target1ConfSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`target1_conf::R`](R) reader structure"]
impl crate::Readable for Target1ConfSpec {}
#[doc = "`write(|w| ..)` method takes [`target1_conf::W`](W) writer structure"]
impl crate::Writable for Target1ConfSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets TARGET1_CONF to value 0"]
impl crate::Resettable for Target1ConfSpec {}
