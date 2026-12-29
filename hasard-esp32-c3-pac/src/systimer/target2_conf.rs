#[doc = "Register `TARGET2_CONF` reader"]
pub type R = crate::R<Target2ConfSpec>;
#[doc = "Register `TARGET2_CONF` writer"]
pub type W = crate::W<Target2ConfSpec>;
#[doc = "Field `TARGET2_PERIOD` reader - target2 period"]
pub type Target2PeriodR = crate::FieldReader<u32>;
#[doc = "Field `TARGET2_PERIOD` writer - target2 period"]
pub type Target2PeriodW<'a, REG> = crate::FieldWriter<'a, REG, 26, u32>;
#[doc = "Field `TARGET2_PERIOD_MODE` reader - Set target2 to period mode"]
pub type Target2PeriodModeR = crate::BitReader;
#[doc = "Field `TARGET2_PERIOD_MODE` writer - Set target2 to period mode"]
pub type Target2PeriodModeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `TARGET2_TIMER_UNIT_SEL` reader - select which unit to compare"]
pub type Target2TimerUnitSelR = crate::BitReader;
#[doc = "Field `TARGET2_TIMER_UNIT_SEL` writer - select which unit to compare"]
pub type Target2TimerUnitSelW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:25 - target2 period"]
    #[inline(always)]
    pub fn target2_period(&self) -> Target2PeriodR {
        Target2PeriodR::new(self.bits & 0x03ff_ffff)
    }
    #[doc = "Bit 30 - Set target2 to period mode"]
    #[inline(always)]
    pub fn target2_period_mode(&self) -> Target2PeriodModeR {
        Target2PeriodModeR::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - select which unit to compare"]
    #[inline(always)]
    pub fn target2_timer_unit_sel(&self) -> Target2TimerUnitSelR {
        Target2TimerUnitSelR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:25 - target2 period"]
    #[inline(always)]
    pub fn target2_period(&mut self) -> Target2PeriodW<'_, Target2ConfSpec> {
        Target2PeriodW::new(self, 0)
    }
    #[doc = "Bit 30 - Set target2 to period mode"]
    #[inline(always)]
    pub fn target2_period_mode(&mut self) -> Target2PeriodModeW<'_, Target2ConfSpec> {
        Target2PeriodModeW::new(self, 30)
    }
    #[doc = "Bit 31 - select which unit to compare"]
    #[inline(always)]
    pub fn target2_timer_unit_sel(&mut self) -> Target2TimerUnitSelW<'_, Target2ConfSpec> {
        Target2TimerUnitSelW::new(self, 31)
    }
}
#[doc = "SYSTIMER_TARGET2_CONF.\n\nYou can [`read`](crate::Reg::read) this register and get [`target2_conf::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`target2_conf::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Target2ConfSpec;
impl crate::RegisterSpec for Target2ConfSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`target2_conf::R`](R) reader structure"]
impl crate::Readable for Target2ConfSpec {}
#[doc = "`write(|w| ..)` method takes [`target2_conf::W`](W) writer structure"]
impl crate::Writable for Target2ConfSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets TARGET2_CONF to value 0"]
impl crate::Resettable for Target2ConfSpec {}
