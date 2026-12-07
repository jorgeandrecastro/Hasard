#[doc = "Register `period_stop` reader"]
pub type R = crate::R<PeriodStopSpec>;
#[doc = "Register `period_stop` writer"]
pub type W = crate::W<PeriodStopSpec>;
#[doc = "Field `phase(0-3)` reader - Length of stop condition phase %s"]
pub type PhaseR = crate::FieldReader;
#[doc = "Field `phase(0-3)` writer - Length of stop condition phase %s"]
pub type PhaseW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `i2c_cr_i2c_prd_p_ph_1` reader - "]
pub type I2cCrI2cPrdPPh1R = crate::FieldReader;
#[doc = "Field `i2c_cr_i2c_prd_p_ph_1` writer - "]
pub type I2cCrI2cPrdPPh1W<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `i2c_cr_i2c_prd_p_ph_2` reader - "]
pub type I2cCrI2cPrdPPh2R = crate::FieldReader;
#[doc = "Field `i2c_cr_i2c_prd_p_ph_2` writer - "]
pub type I2cCrI2cPrdPPh2W<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `i2c_cr_i2c_prd_p_ph_3` reader - "]
pub type I2cCrI2cPrdPPh3R = crate::FieldReader;
#[doc = "Field `i2c_cr_i2c_prd_p_ph_3` writer - "]
pub type I2cCrI2cPrdPPh3W<'a, REG> = crate::FieldWriter<'a, REG, 8>;
impl R {
    #[doc = "Length of stop condition phase (0-3)"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `phase0` field.</div>"]
    #[inline(always)]
    pub fn phase(&self, n: u8) -> PhaseR {
        #[allow(clippy::no_effect)]
        [(); 4][n as usize];
        PhaseR::new(((self.bits >> (n * 8)) & 0xff) as u8)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "Length of stop condition phase (0-3)"]
    #[inline(always)]
    pub fn phase_iter(&self) -> impl Iterator<Item = PhaseR> + '_ {
        (0..4).map(move |n| PhaseR::new(((self.bits >> (n * 8)) & 0xff) as u8))
    }
    #[doc = "Bits 0:7 - Length of stop condition phase 0"]
    #[inline(always)]
    pub fn phase0(&self) -> PhaseR {
        PhaseR::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - Length of stop condition phase 1"]
    #[inline(always)]
    pub fn phase1(&self) -> PhaseR {
        PhaseR::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:23 - Length of stop condition phase 2"]
    #[inline(always)]
    pub fn phase2(&self) -> PhaseR {
        PhaseR::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bits 24:31 - Length of stop condition phase 3"]
    #[inline(always)]
    pub fn phase3(&self) -> PhaseR {
        PhaseR::new(((self.bits >> 24) & 0xff) as u8)
    }
    #[doc = "Bits 8:15"]
    #[inline(always)]
    pub fn i2c_cr_i2c_prd_p_ph_1(&self) -> I2cCrI2cPrdPPh1R {
        I2cCrI2cPrdPPh1R::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:23"]
    #[inline(always)]
    pub fn i2c_cr_i2c_prd_p_ph_2(&self) -> I2cCrI2cPrdPPh2R {
        I2cCrI2cPrdPPh2R::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bits 24:31"]
    #[inline(always)]
    pub fn i2c_cr_i2c_prd_p_ph_3(&self) -> I2cCrI2cPrdPPh3R {
        I2cCrI2cPrdPPh3R::new(((self.bits >> 24) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Length of stop condition phase (0-3)"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `phase0` field.</div>"]
    #[inline(always)]
    pub fn phase(&mut self, n: u8) -> PhaseW<'_, PeriodStopSpec> {
        #[allow(clippy::no_effect)]
        [(); 4][n as usize];
        PhaseW::new(self, n * 8)
    }
    #[doc = "Bits 0:7 - Length of stop condition phase 0"]
    #[inline(always)]
    pub fn phase0(&mut self) -> PhaseW<'_, PeriodStopSpec> {
        PhaseW::new(self, 0)
    }
    #[doc = "Bits 8:15 - Length of stop condition phase 1"]
    #[inline(always)]
    pub fn phase1(&mut self) -> PhaseW<'_, PeriodStopSpec> {
        PhaseW::new(self, 8)
    }
    #[doc = "Bits 16:23 - Length of stop condition phase 2"]
    #[inline(always)]
    pub fn phase2(&mut self) -> PhaseW<'_, PeriodStopSpec> {
        PhaseW::new(self, 16)
    }
    #[doc = "Bits 24:31 - Length of stop condition phase 3"]
    #[inline(always)]
    pub fn phase3(&mut self) -> PhaseW<'_, PeriodStopSpec> {
        PhaseW::new(self, 24)
    }
    #[doc = "Bits 8:15"]
    #[inline(always)]
    pub fn i2c_cr_i2c_prd_p_ph_1(&mut self) -> I2cCrI2cPrdPPh1W<'_, PeriodStopSpec> {
        I2cCrI2cPrdPPh1W::new(self, 8)
    }
    #[doc = "Bits 16:23"]
    #[inline(always)]
    pub fn i2c_cr_i2c_prd_p_ph_2(&mut self) -> I2cCrI2cPrdPPh2W<'_, PeriodStopSpec> {
        I2cCrI2cPrdPPh2W::new(self, 16)
    }
    #[doc = "Bits 24:31"]
    #[inline(always)]
    pub fn i2c_cr_i2c_prd_p_ph_3(&mut self) -> I2cCrI2cPrdPPh3W<'_, PeriodStopSpec> {
        I2cCrI2cPrdPPh3W::new(self, 24)
    }
}
#[doc = "Duration of stop phase\n\nYou can [`read`](crate::Reg::read) this register and get [`period_stop::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`period_stop::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PeriodStopSpec;
impl crate::RegisterSpec for PeriodStopSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`period_stop::R`](R) reader structure"]
impl crate::Readable for PeriodStopSpec {}
#[doc = "`write(|w| ..)` method takes [`period_stop::W`](W) writer structure"]
impl crate::Writable for PeriodStopSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets period_stop to value 0x0f0f_0f0f"]
impl crate::Resettable for PeriodStopSpec {
    const RESET_VALUE: u32 = 0x0f0f_0f0f;
}
