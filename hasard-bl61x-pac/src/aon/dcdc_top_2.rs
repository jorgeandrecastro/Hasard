#[doc = "Register `dcdc_top_2` reader"]
pub type R = crate::R<DcdcTop2Spec>;
#[doc = "Register `dcdc_top_2` writer"]
pub type W = crate::W<DcdcTop2Spec>;
#[doc = "Field `dcdc_vout_trim_aon` reader - "]
pub type DcdcVoutTrimAonR = crate::FieldReader;
#[doc = "Field `dcdc_vout_trim_aon` writer - "]
pub type DcdcVoutTrimAonW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `dcdc_osc_ss_rstn_aon` reader - "]
pub type DcdcOscSsRstnAonR = crate::BitReader;
#[doc = "Field `dcdc_osc_ss_rstn_aon` writer - "]
pub type DcdcOscSsRstnAonW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `dcdc_osc_ss_en_aon` reader - "]
pub type DcdcOscSsEnAonR = crate::BitReader;
#[doc = "Field `dcdc_osc_ss_en_aon` writer - "]
pub type DcdcOscSsEnAonW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `dcdc_osc_ss_period_aon` reader - "]
pub type DcdcOscSsPeriodAonR = crate::FieldReader;
#[doc = "Field `dcdc_osc_ss_period_aon` writer - "]
pub type DcdcOscSsPeriodAonW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `dcdc_osc_ss_fdev_aon` reader - "]
pub type DcdcOscSsFdevAonR = crate::FieldReader;
#[doc = "Field `dcdc_osc_ss_fdev_aon` writer - "]
pub type DcdcOscSsFdevAonW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `dcdc_comp_gm_sel_aon` reader - "]
pub type DcdcCompGmSelAonR = crate::FieldReader;
#[doc = "Field `dcdc_comp_gm_sel_aon` writer - "]
pub type DcdcCompGmSelAonW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `dcdc_isense_trim_aon` reader - "]
pub type DcdcIsenseTrimAonR = crate::FieldReader;
#[doc = "Field `dcdc_isense_trim_aon` writer - "]
pub type DcdcIsenseTrimAonW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `dcdc_vc_clamp_vth_aon` reader - "]
pub type DcdcVcClampVthAonR = crate::FieldReader;
#[doc = "Field `dcdc_vc_clamp_vth_aon` writer - "]
pub type DcdcVcClampVthAonW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `dcdc_ocp_vth_aon` reader - "]
pub type DcdcOcpVthAonR = crate::FieldReader;
#[doc = "Field `dcdc_ocp_vth_aon` writer - "]
pub type DcdcOcpVthAonW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `dcdc_ocp_rst_aon` reader - "]
pub type DcdcOcpRstAonR = crate::BitReader;
#[doc = "Field `dcdc_ocp_rst_aon` writer - "]
pub type DcdcOcpRstAonW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `dcdc_ocp_out_aon` reader - "]
pub type DcdcOcpOutAonR = crate::BitReader;
#[doc = "Field `dcdc_drv_sr_aon` reader - "]
pub type DcdcDrvSrAonR = crate::FieldReader;
#[doc = "Field `dcdc_drv_sr_aon` writer - "]
pub type DcdcDrvSrAonW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bits 0:3"]
    #[inline(always)]
    pub fn dcdc_vout_trim_aon(&self) -> DcdcVoutTrimAonR {
        DcdcVoutTrimAonR::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn dcdc_osc_ss_rstn_aon(&self) -> DcdcOscSsRstnAonR {
        DcdcOscSsRstnAonR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn dcdc_osc_ss_en_aon(&self) -> DcdcOscSsEnAonR {
        DcdcOscSsEnAonR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bits 8:9"]
    #[inline(always)]
    pub fn dcdc_osc_ss_period_aon(&self) -> DcdcOscSsPeriodAonR {
        DcdcOscSsPeriodAonR::new(((self.bits >> 8) & 3) as u8)
    }
    #[doc = "Bits 10:11"]
    #[inline(always)]
    pub fn dcdc_osc_ss_fdev_aon(&self) -> DcdcOscSsFdevAonR {
        DcdcOscSsFdevAonR::new(((self.bits >> 10) & 3) as u8)
    }
    #[doc = "Bits 12:14"]
    #[inline(always)]
    pub fn dcdc_comp_gm_sel_aon(&self) -> DcdcCompGmSelAonR {
        DcdcCompGmSelAonR::new(((self.bits >> 12) & 7) as u8)
    }
    #[doc = "Bits 16:18"]
    #[inline(always)]
    pub fn dcdc_isense_trim_aon(&self) -> DcdcIsenseTrimAonR {
        DcdcIsenseTrimAonR::new(((self.bits >> 16) & 7) as u8)
    }
    #[doc = "Bits 20:22"]
    #[inline(always)]
    pub fn dcdc_vc_clamp_vth_aon(&self) -> DcdcVcClampVthAonR {
        DcdcVcClampVthAonR::new(((self.bits >> 20) & 7) as u8)
    }
    #[doc = "Bits 24:26"]
    #[inline(always)]
    pub fn dcdc_ocp_vth_aon(&self) -> DcdcOcpVthAonR {
        DcdcOcpVthAonR::new(((self.bits >> 24) & 7) as u8)
    }
    #[doc = "Bit 27"]
    #[inline(always)]
    pub fn dcdc_ocp_rst_aon(&self) -> DcdcOcpRstAonR {
        DcdcOcpRstAonR::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn dcdc_ocp_out_aon(&self) -> DcdcOcpOutAonR {
        DcdcOcpOutAonR::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bits 29:30"]
    #[inline(always)]
    pub fn dcdc_drv_sr_aon(&self) -> DcdcDrvSrAonR {
        DcdcDrvSrAonR::new(((self.bits >> 29) & 3) as u8)
    }
}
impl W {
    #[doc = "Bits 0:3"]
    #[inline(always)]
    pub fn dcdc_vout_trim_aon(&mut self) -> DcdcVoutTrimAonW<'_, DcdcTop2Spec> {
        DcdcVoutTrimAonW::new(self, 0)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn dcdc_osc_ss_rstn_aon(&mut self) -> DcdcOscSsRstnAonW<'_, DcdcTop2Spec> {
        DcdcOscSsRstnAonW::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn dcdc_osc_ss_en_aon(&mut self) -> DcdcOscSsEnAonW<'_, DcdcTop2Spec> {
        DcdcOscSsEnAonW::new(self, 5)
    }
    #[doc = "Bits 8:9"]
    #[inline(always)]
    pub fn dcdc_osc_ss_period_aon(&mut self) -> DcdcOscSsPeriodAonW<'_, DcdcTop2Spec> {
        DcdcOscSsPeriodAonW::new(self, 8)
    }
    #[doc = "Bits 10:11"]
    #[inline(always)]
    pub fn dcdc_osc_ss_fdev_aon(&mut self) -> DcdcOscSsFdevAonW<'_, DcdcTop2Spec> {
        DcdcOscSsFdevAonW::new(self, 10)
    }
    #[doc = "Bits 12:14"]
    #[inline(always)]
    pub fn dcdc_comp_gm_sel_aon(&mut self) -> DcdcCompGmSelAonW<'_, DcdcTop2Spec> {
        DcdcCompGmSelAonW::new(self, 12)
    }
    #[doc = "Bits 16:18"]
    #[inline(always)]
    pub fn dcdc_isense_trim_aon(&mut self) -> DcdcIsenseTrimAonW<'_, DcdcTop2Spec> {
        DcdcIsenseTrimAonW::new(self, 16)
    }
    #[doc = "Bits 20:22"]
    #[inline(always)]
    pub fn dcdc_vc_clamp_vth_aon(&mut self) -> DcdcVcClampVthAonW<'_, DcdcTop2Spec> {
        DcdcVcClampVthAonW::new(self, 20)
    }
    #[doc = "Bits 24:26"]
    #[inline(always)]
    pub fn dcdc_ocp_vth_aon(&mut self) -> DcdcOcpVthAonW<'_, DcdcTop2Spec> {
        DcdcOcpVthAonW::new(self, 24)
    }
    #[doc = "Bit 27"]
    #[inline(always)]
    pub fn dcdc_ocp_rst_aon(&mut self) -> DcdcOcpRstAonW<'_, DcdcTop2Spec> {
        DcdcOcpRstAonW::new(self, 27)
    }
    #[doc = "Bits 29:30"]
    #[inline(always)]
    pub fn dcdc_drv_sr_aon(&mut self) -> DcdcDrvSrAonW<'_, DcdcTop2Spec> {
        DcdcDrvSrAonW::new(self, 29)
    }
}
#[doc = "dcdc_top_2 register\n\nYou can [`read`](crate::Reg::read) this register and get [`dcdc_top_2::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dcdc_top_2::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DcdcTop2Spec;
impl crate::RegisterSpec for DcdcTop2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dcdc_top_2::R`](R) reader structure"]
impl crate::Readable for DcdcTop2Spec {}
#[doc = "`write(|w| ..)` method takes [`dcdc_top_2::W`](W) writer structure"]
impl crate::Writable for DcdcTop2Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets dcdc_top_2 to value 0x6444_4008"]
impl crate::Resettable for DcdcTop2Spec {
    const RESET_VALUE: u32 = 0x6444_4008;
}
