#[doc = "Register `pwm_mc0_config0` reader"]
pub type R = crate::R<PwmMc0Config0Spec>;
#[doc = "Register `pwm_mc0_config0` writer"]
pub type W = crate::W<PwmMc0Config0Spec>;
#[doc = "Field `pwm_clk_div` reader - "]
pub type PwmClkDivR = crate::FieldReader<u16>;
#[doc = "Field `pwm_clk_div` writer - "]
pub type PwmClkDivW<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
#[doc = "Field `pwm_stop_on_rept` reader - "]
pub type PwmStopOnReptR = crate::BitReader;
#[doc = "Field `pwm_stop_on_rept` writer - "]
pub type PwmStopOnReptW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pwm_adc_trg_src` reader - "]
pub type PwmAdcTrgSrcR = crate::FieldReader;
#[doc = "Field `pwm_adc_trg_src` writer - "]
pub type PwmAdcTrgSrcW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `pwm_sw_break_en` reader - "]
pub type PwmSwBreakEnR = crate::BitReader;
#[doc = "Field `pwm_sw_break_en` writer - "]
pub type PwmSwBreakEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pwm_ext_break_en` reader - "]
pub type PwmExtBreakEnR = crate::BitReader;
#[doc = "Field `pwm_ext_break_en` writer - "]
pub type PwmExtBreakEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pwm_ext_break_pl` reader - "]
pub type PwmExtBreakPlR = crate::BitReader;
#[doc = "Field `pwm_ext_break_pl` writer - "]
pub type PwmExtBreakPlW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pwm_stop_en` reader - "]
pub type PwmStopEnR = crate::BitReader;
#[doc = "Field `pwm_stop_en` writer - "]
pub type PwmStopEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pwm_stop_mode` reader - "]
pub type PwmStopModeR = crate::BitReader;
#[doc = "Field `pwm_stop_mode` writer - "]
pub type PwmStopModeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pwm_sts_stop` reader - "]
pub type PwmStsStopR = crate::BitReader;
#[doc = "Field `pwm_sts_stop` writer - "]
pub type PwmStsStopW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pwm_reg_clk_sel` reader - "]
pub type PwmRegClkSelR = crate::FieldReader;
#[doc = "Field `pwm_reg_clk_sel` writer - "]
pub type PwmRegClkSelW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bits 0:15"]
    #[inline(always)]
    pub fn pwm_clk_div(&self) -> PwmClkDivR {
        PwmClkDivR::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bit 19"]
    #[inline(always)]
    pub fn pwm_stop_on_rept(&self) -> PwmStopOnReptR {
        PwmStopOnReptR::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bits 20:23"]
    #[inline(always)]
    pub fn pwm_adc_trg_src(&self) -> PwmAdcTrgSrcR {
        PwmAdcTrgSrcR::new(((self.bits >> 20) & 0x0f) as u8)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn pwm_sw_break_en(&self) -> PwmSwBreakEnR {
        PwmSwBreakEnR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn pwm_ext_break_en(&self) -> PwmExtBreakEnR {
        PwmExtBreakEnR::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn pwm_ext_break_pl(&self) -> PwmExtBreakPlR {
        PwmExtBreakPlR::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27"]
    #[inline(always)]
    pub fn pwm_stop_en(&self) -> PwmStopEnR {
        PwmStopEnR::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn pwm_stop_mode(&self) -> PwmStopModeR {
        PwmStopModeR::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29"]
    #[inline(always)]
    pub fn pwm_sts_stop(&self) -> PwmStsStopR {
        PwmStsStopR::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bits 30:31"]
    #[inline(always)]
    pub fn pwm_reg_clk_sel(&self) -> PwmRegClkSelR {
        PwmRegClkSelR::new(((self.bits >> 30) & 3) as u8)
    }
}
impl W {
    #[doc = "Bits 0:15"]
    #[inline(always)]
    pub fn pwm_clk_div(&mut self) -> PwmClkDivW<'_, PwmMc0Config0Spec> {
        PwmClkDivW::new(self, 0)
    }
    #[doc = "Bit 19"]
    #[inline(always)]
    pub fn pwm_stop_on_rept(&mut self) -> PwmStopOnReptW<'_, PwmMc0Config0Spec> {
        PwmStopOnReptW::new(self, 19)
    }
    #[doc = "Bits 20:23"]
    #[inline(always)]
    pub fn pwm_adc_trg_src(&mut self) -> PwmAdcTrgSrcW<'_, PwmMc0Config0Spec> {
        PwmAdcTrgSrcW::new(self, 20)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn pwm_sw_break_en(&mut self) -> PwmSwBreakEnW<'_, PwmMc0Config0Spec> {
        PwmSwBreakEnW::new(self, 24)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn pwm_ext_break_en(&mut self) -> PwmExtBreakEnW<'_, PwmMc0Config0Spec> {
        PwmExtBreakEnW::new(self, 25)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn pwm_ext_break_pl(&mut self) -> PwmExtBreakPlW<'_, PwmMc0Config0Spec> {
        PwmExtBreakPlW::new(self, 26)
    }
    #[doc = "Bit 27"]
    #[inline(always)]
    pub fn pwm_stop_en(&mut self) -> PwmStopEnW<'_, PwmMc0Config0Spec> {
        PwmStopEnW::new(self, 27)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn pwm_stop_mode(&mut self) -> PwmStopModeW<'_, PwmMc0Config0Spec> {
        PwmStopModeW::new(self, 28)
    }
    #[doc = "Bit 29"]
    #[inline(always)]
    pub fn pwm_sts_stop(&mut self) -> PwmStsStopW<'_, PwmMc0Config0Spec> {
        PwmStsStopW::new(self, 29)
    }
    #[doc = "Bits 30:31"]
    #[inline(always)]
    pub fn pwm_reg_clk_sel(&mut self) -> PwmRegClkSelW<'_, PwmMc0Config0Spec> {
        PwmRegClkSelW::new(self, 30)
    }
}
#[doc = "pwm_mc0_config0 (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`pwm_mc0_config0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwm_mc0_config0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PwmMc0Config0Spec;
impl crate::RegisterSpec for PwmMc0Config0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pwm_mc0_config0::R`](R) reader structure"]
impl crate::Readable for PwmMc0Config0Spec {}
#[doc = "`write(|w| ..)` method takes [`pwm_mc0_config0::W`](W) writer structure"]
impl crate::Writable for PwmMc0Config0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets pwm_mc0_config0 to value 0"]
impl crate::Resettable for PwmMc0Config0Spec {}
