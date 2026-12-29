#[doc = "Register `TARGET0_CONF` reader"]
pub type R = crate::R<Target0ConfSpec>;
#[doc = "Register `TARGET0_CONF` writer"]
pub type W = crate::W<Target0ConfSpec>;
#[doc = "Field `TARGET0_PERIOD` reader - target0 period"]
pub type Target0PeriodR = crate::FieldReader<u32>;
#[doc = "Field `TARGET0_PERIOD` writer - target0 period"]
pub type Target0PeriodW<'a, REG> = crate::FieldWriter<'a, REG, 26, u32>;
#[doc = "Field `TARGET0_PERIOD_MODE` reader - Set target0 to period mode"]
pub type Target0PeriodModeR = crate::BitReader;
#[doc = "Field `TARGET0_PERIOD_MODE` writer - Set target0 to period mode"]
pub type Target0PeriodModeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `TARGET0_TIMER_UNIT_SEL` reader - select which unit to compare"]
pub type Target0TimerUnitSelR = crate::BitReader;
#[doc = "Field `TARGET0_TIMER_UNIT_SEL` writer - select which unit to compare"]
pub type Target0TimerUnitSelW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:25 - target0 period"]
    #[inline(always)]
    pub fn target0_period(&self) -> Target0PeriodR {
        Target0PeriodR::new(self.bits & 0x03ff_ffff)
    }
    #[doc = "Bit 30 - Set target0 to period mode"]
    #[inline(always)]
    pub fn target0_period_mode(&self) -> Target0PeriodModeR {
        Target0PeriodModeR::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - select which unit to compare"]
    #[inline(always)]
    pub fn target0_timer_unit_sel(&self) -> Target0TimerUnitSelR {
        Target0TimerUnitSelR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:25 - target0 period"]
    #[inline(always)]
    pub fn target0_period(&mut self) -> Target0PeriodW<'_, Target0ConfSpec> {
        Target0PeriodW::new(self, 0)
    }
    #[doc = "Bit 30 - Set target0 to period mode"]
    #[inline(always)]
    pub fn target0_period_mode(&mut self) -> Target0PeriodModeW<'_, Target0ConfSpec> {
        Target0PeriodModeW::new(self, 30)
    }
    #[doc = "Bit 31 - select which unit to compare"]
    #[inline(always)]
    pub fn target0_timer_unit_sel(&mut self) -> Target0TimerUnitSelW<'_, Target0ConfSpec> {
        Target0TimerUnitSelW::new(self, 31)
    }
}
#[doc = "SYSTIMER_TARGET0_CONF.\n\nYou can [`read`](crate::Reg::read) this register and get [`target0_conf::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`target0_conf::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Target0ConfSpec;
impl crate::RegisterSpec for Target0ConfSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`target0_conf::R`](R) reader structure"]
impl crate::Readable for Target0ConfSpec {}
#[doc = "`write(|w| ..)` method takes [`target0_conf::W`](W) writer structure"]
impl crate::Writable for Target0ConfSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets TARGET0_CONF to value 0"]
impl crate::Resettable for Target0ConfSpec {}
