#[doc = "Register `dcdc_top_0` reader"]
pub type R = crate::R<DcdcTop0Spec>;
#[doc = "Register `dcdc_top_0` writer"]
pub type W = crate::W<DcdcTop0Spec>;
#[doc = "Field `dcdc_vout_sel_aon` reader - "]
pub type DcdcVoutSelAonR = crate::FieldReader;
#[doc = "Field `dcdc_vout_sel_aon` writer - "]
pub type DcdcVoutSelAonW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `dcdc_vpfm_aon` reader - "]
pub type DcdcVpfmAonR = crate::FieldReader;
#[doc = "Field `dcdc_vpfm_aon` writer - "]
pub type DcdcVpfmAonW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `dcdc_osc_2m_mode_aon` reader - "]
pub type DcdcOsc2mModeAonR = crate::BitReader;
#[doc = "Field `dcdc_osc_2m_mode_aon` writer - "]
pub type DcdcOsc2mModeAonW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `dcdc_osc_freq_trim_aon` reader - "]
pub type DcdcOscFreqTrimAonR = crate::FieldReader;
#[doc = "Field `dcdc_osc_freq_trim_aon` writer - "]
pub type DcdcOscFreqTrimAonW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `dcdc_slope_curr_sel_aon` reader - "]
pub type DcdcSlopeCurrSelAonR = crate::FieldReader;
#[doc = "Field `dcdc_slope_curr_sel_aon` writer - "]
pub type DcdcSlopeCurrSelAonW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `dcdc_en_stop_osc_aon` reader - "]
pub type DcdcEnStopOscAonR = crate::BitReader;
#[doc = "Field `dcdc_en_stop_osc_aon` writer - "]
pub type DcdcEnStopOscAonW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `dcdc_en_slow_osc_aon` reader - "]
pub type DcdcEnSlowOscAonR = crate::BitReader;
#[doc = "Field `dcdc_en_slow_osc_aon` writer - "]
pub type DcdcEnSlowOscAonW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `dcdc_en_osc_inhibit_t2_aon` reader - "]
pub type DcdcEnOscInhibitT2AonR = crate::BitReader;
#[doc = "Field `dcdc_en_osc_inhibit_t2_aon` writer - "]
pub type DcdcEnOscInhibitT2AonW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `dcdc_sstart_time_aon` reader - "]
pub type DcdcSstartTimeAonR = crate::FieldReader;
#[doc = "Field `dcdc_sstart_time_aon` writer - "]
pub type DcdcSstartTimeAonW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `dcdc_dis_aon` reader - "]
pub type DcdcDisAonR = crate::BitReader;
#[doc = "Field `dcdc_dis_aon` writer - "]
pub type DcdcDisAonW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `dcdc_rdy_aon` reader - "]
pub type DcdcRdyAonR = crate::BitReader;
impl R {
    #[doc = "Bits 0:4"]
    #[inline(always)]
    pub fn dcdc_vout_sel_aon(&self) -> DcdcVoutSelAonR {
        DcdcVoutSelAonR::new((self.bits & 0x1f) as u8)
    }
    #[doc = "Bits 8:11"]
    #[inline(always)]
    pub fn dcdc_vpfm_aon(&self) -> DcdcVpfmAonR {
        DcdcVpfmAonR::new(((self.bits >> 8) & 0x0f) as u8)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn dcdc_osc_2m_mode_aon(&self) -> DcdcOsc2mModeAonR {
        DcdcOsc2mModeAonR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn dcdc_osc_freq_trim_aon(&self) -> DcdcOscFreqTrimAonR {
        DcdcOscFreqTrimAonR::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bits 20:24"]
    #[inline(always)]
    pub fn dcdc_slope_curr_sel_aon(&self) -> DcdcSlopeCurrSelAonR {
        DcdcSlopeCurrSelAonR::new(((self.bits >> 20) & 0x1f) as u8)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn dcdc_en_stop_osc_aon(&self) -> DcdcEnStopOscAonR {
        DcdcEnStopOscAonR::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn dcdc_en_slow_osc_aon(&self) -> DcdcEnSlowOscAonR {
        DcdcEnSlowOscAonR::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27"]
    #[inline(always)]
    pub fn dcdc_en_osc_inhibit_t2_aon(&self) -> DcdcEnOscInhibitT2AonR {
        DcdcEnOscInhibitT2AonR::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bits 28:29"]
    #[inline(always)]
    pub fn dcdc_sstart_time_aon(&self) -> DcdcSstartTimeAonR {
        DcdcSstartTimeAonR::new(((self.bits >> 28) & 3) as u8)
    }
    #[doc = "Bit 30"]
    #[inline(always)]
    pub fn dcdc_dis_aon(&self) -> DcdcDisAonR {
        DcdcDisAonR::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn dcdc_rdy_aon(&self) -> DcdcRdyAonR {
        DcdcRdyAonR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:4"]
    #[inline(always)]
    pub fn dcdc_vout_sel_aon(&mut self) -> DcdcVoutSelAonW<'_, DcdcTop0Spec> {
        DcdcVoutSelAonW::new(self, 0)
    }
    #[doc = "Bits 8:11"]
    #[inline(always)]
    pub fn dcdc_vpfm_aon(&mut self) -> DcdcVpfmAonW<'_, DcdcTop0Spec> {
        DcdcVpfmAonW::new(self, 8)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn dcdc_osc_2m_mode_aon(&mut self) -> DcdcOsc2mModeAonW<'_, DcdcTop0Spec> {
        DcdcOsc2mModeAonW::new(self, 12)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn dcdc_osc_freq_trim_aon(&mut self) -> DcdcOscFreqTrimAonW<'_, DcdcTop0Spec> {
        DcdcOscFreqTrimAonW::new(self, 16)
    }
    #[doc = "Bits 20:24"]
    #[inline(always)]
    pub fn dcdc_slope_curr_sel_aon(&mut self) -> DcdcSlopeCurrSelAonW<'_, DcdcTop0Spec> {
        DcdcSlopeCurrSelAonW::new(self, 20)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn dcdc_en_stop_osc_aon(&mut self) -> DcdcEnStopOscAonW<'_, DcdcTop0Spec> {
        DcdcEnStopOscAonW::new(self, 25)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn dcdc_en_slow_osc_aon(&mut self) -> DcdcEnSlowOscAonW<'_, DcdcTop0Spec> {
        DcdcEnSlowOscAonW::new(self, 26)
    }
    #[doc = "Bit 27"]
    #[inline(always)]
    pub fn dcdc_en_osc_inhibit_t2_aon(&mut self) -> DcdcEnOscInhibitT2AonW<'_, DcdcTop0Spec> {
        DcdcEnOscInhibitT2AonW::new(self, 27)
    }
    #[doc = "Bits 28:29"]
    #[inline(always)]
    pub fn dcdc_sstart_time_aon(&mut self) -> DcdcSstartTimeAonW<'_, DcdcTop0Spec> {
        DcdcSstartTimeAonW::new(self, 28)
    }
    #[doc = "Bit 30"]
    #[inline(always)]
    pub fn dcdc_dis_aon(&mut self) -> DcdcDisAonW<'_, DcdcTop0Spec> {
        DcdcDisAonW::new(self, 30)
    }
}
#[doc = "dcdc_top_0 register\n\nYou can [`read`](crate::Reg::read) this register and get [`dcdc_top_0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dcdc_top_0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DcdcTop0Spec;
impl crate::RegisterSpec for DcdcTop0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dcdc_top_0::R`](R) reader structure"]
impl crate::Readable for DcdcTop0Spec {}
#[doc = "`write(|w| ..)` method takes [`dcdc_top_0::W`](W) writer structure"]
impl crate::Writable for DcdcTop0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets dcdc_top_0 to value 0x8258_071b"]
impl crate::Resettable for DcdcTop0Spec {
    const RESET_VALUE: u32 = 0x8258_071b;
}
