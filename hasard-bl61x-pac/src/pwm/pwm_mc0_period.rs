#[doc = "Register `pwm_mc0_period` reader"]
pub type R = crate::R<PwmMc0PeriodSpec>;
#[doc = "Register `pwm_mc0_period` writer"]
pub type W = crate::W<PwmMc0PeriodSpec>;
#[doc = "Field `pwm_period` reader - "]
pub type PwmPeriodR = crate::FieldReader<u16>;
#[doc = "Field `pwm_period` writer - "]
pub type PwmPeriodW<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
#[doc = "Field `pwm_int_period_cnt` reader - "]
pub type PwmIntPeriodCntR = crate::FieldReader<u16>;
#[doc = "Field `pwm_int_period_cnt` writer - "]
pub type PwmIntPeriodCntW<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
impl R {
    #[doc = "Bits 0:15"]
    #[inline(always)]
    pub fn pwm_period(&self) -> PwmPeriodR {
        PwmPeriodR::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31"]
    #[inline(always)]
    pub fn pwm_int_period_cnt(&self) -> PwmIntPeriodCntR {
        PwmIntPeriodCntR::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15"]
    #[inline(always)]
    pub fn pwm_period(&mut self) -> PwmPeriodW<'_, PwmMc0PeriodSpec> {
        PwmPeriodW::new(self, 0)
    }
    #[doc = "Bits 16:31"]
    #[inline(always)]
    pub fn pwm_int_period_cnt(&mut self) -> PwmIntPeriodCntW<'_, PwmMc0PeriodSpec> {
        PwmIntPeriodCntW::new(self, 16)
    }
}
#[doc = "pwm_mc0_period (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`pwm_mc0_period::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwm_mc0_period::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PwmMc0PeriodSpec;
impl crate::RegisterSpec for PwmMc0PeriodSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pwm_mc0_period::R`](R) reader structure"]
impl crate::Readable for PwmMc0PeriodSpec {}
#[doc = "`write(|w| ..)` method takes [`pwm_mc0_period::W`](W) writer structure"]
impl crate::Writable for PwmMc0PeriodSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets pwm_mc0_period to value 0"]
impl crate::Resettable for PwmMc0PeriodSpec {}
