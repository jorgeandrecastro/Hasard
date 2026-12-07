#[doc = "Register `wifi_pll_cfg12` reader"]
pub type R = crate::R<WifiPllCfg12Spec>;
#[doc = "Register `wifi_pll_cfg12` writer"]
pub type W = crate::W<WifiPllCfg12Spec>;
#[doc = "Field `sscdiv_sdmin` reader - "]
pub type SscdivSdminR = crate::FieldReader<u32>;
#[doc = "Field `sscdiv_sdmin` writer - "]
pub type SscdivSdminW<'a, REG> = crate::FieldWriter<'a, REG, 19, u32>;
#[doc = "Field `sscdiv_sdm_bypass` reader - "]
pub type SscdivSdmBypassR = crate::BitReader;
#[doc = "Field `sscdiv_sdm_bypass` writer - "]
pub type SscdivSdmBypassW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `sscdiv_sdm_order_sel` reader - "]
pub type SscdivSdmOrderSelR = crate::BitReader;
#[doc = "Field `sscdiv_sdm_order_sel` writer - "]
pub type SscdivSdmOrderSelW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `sscdiv_sdm_sig_dith_sel` reader - "]
pub type SscdivSdmSigDithSelR = crate::FieldReader;
#[doc = "Field `sscdiv_sdm_sig_dith_sel` writer - "]
pub type SscdivSdmSigDithSelW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `sscdiv_div2_en` reader - "]
pub type SscdivDiv2EnR = crate::BitReader;
#[doc = "Field `sscdiv_div2_en` writer - "]
pub type SscdivDiv2EnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `sscdiv_clkout_en` reader - "]
pub type SscdivClkoutEnR = crate::BitReader;
#[doc = "Field `sscdiv_clkout_en` writer - "]
pub type SscdivClkoutEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `sscdiv_sel_sample_clk` reader - "]
pub type SscdivSelSampleClkR = crate::FieldReader;
#[doc = "Field `sscdiv_sel_sample_clk` writer - "]
pub type SscdivSelSampleClkW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `sscdiv_rstb` reader - "]
pub type SscdivRstbR = crate::BitReader;
#[doc = "Field `sscdiv_rstb` writer - "]
pub type SscdivRstbW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pu_sscdiv_mmdiv` reader - "]
pub type PuSscdivMmdivR = crate::BitReader;
#[doc = "Field `pu_sscdiv_mmdiv` writer - "]
pub type PuSscdivMmdivW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:18"]
    #[inline(always)]
    pub fn sscdiv_sdmin(&self) -> SscdivSdminR {
        SscdivSdminR::new(self.bits & 0x0007_ffff)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn sscdiv_sdm_bypass(&self) -> SscdivSdmBypassR {
        SscdivSdmBypassR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn sscdiv_sdm_order_sel(&self) -> SscdivSdmOrderSelR {
        SscdivSdmOrderSelR::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bits 22:23"]
    #[inline(always)]
    pub fn sscdiv_sdm_sig_dith_sel(&self) -> SscdivSdmSigDithSelR {
        SscdivSdmSigDithSelR::new(((self.bits >> 22) & 3) as u8)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn sscdiv_div2_en(&self) -> SscdivDiv2EnR {
        SscdivDiv2EnR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn sscdiv_clkout_en(&self) -> SscdivClkoutEnR {
        SscdivClkoutEnR::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bits 26:27"]
    #[inline(always)]
    pub fn sscdiv_sel_sample_clk(&self) -> SscdivSelSampleClkR {
        SscdivSelSampleClkR::new(((self.bits >> 26) & 3) as u8)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn sscdiv_rstb(&self) -> SscdivRstbR {
        SscdivRstbR::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29"]
    #[inline(always)]
    pub fn pu_sscdiv_mmdiv(&self) -> PuSscdivMmdivR {
        PuSscdivMmdivR::new(((self.bits >> 29) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:18"]
    #[inline(always)]
    pub fn sscdiv_sdmin(&mut self) -> SscdivSdminW<'_, WifiPllCfg12Spec> {
        SscdivSdminW::new(self, 0)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn sscdiv_sdm_bypass(&mut self) -> SscdivSdmBypassW<'_, WifiPllCfg12Spec> {
        SscdivSdmBypassW::new(self, 20)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn sscdiv_sdm_order_sel(&mut self) -> SscdivSdmOrderSelW<'_, WifiPllCfg12Spec> {
        SscdivSdmOrderSelW::new(self, 21)
    }
    #[doc = "Bits 22:23"]
    #[inline(always)]
    pub fn sscdiv_sdm_sig_dith_sel(&mut self) -> SscdivSdmSigDithSelW<'_, WifiPllCfg12Spec> {
        SscdivSdmSigDithSelW::new(self, 22)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn sscdiv_div2_en(&mut self) -> SscdivDiv2EnW<'_, WifiPllCfg12Spec> {
        SscdivDiv2EnW::new(self, 24)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn sscdiv_clkout_en(&mut self) -> SscdivClkoutEnW<'_, WifiPllCfg12Spec> {
        SscdivClkoutEnW::new(self, 25)
    }
    #[doc = "Bits 26:27"]
    #[inline(always)]
    pub fn sscdiv_sel_sample_clk(&mut self) -> SscdivSelSampleClkW<'_, WifiPllCfg12Spec> {
        SscdivSelSampleClkW::new(self, 26)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn sscdiv_rstb(&mut self) -> SscdivRstbW<'_, WifiPllCfg12Spec> {
        SscdivRstbW::new(self, 28)
    }
    #[doc = "Bit 29"]
    #[inline(always)]
    pub fn pu_sscdiv_mmdiv(&mut self) -> PuSscdivMmdivW<'_, WifiPllCfg12Spec> {
        PuSscdivMmdivW::new(self, 29)
    }
}
#[doc = "wifi_pll_cfg12 register\n\nYou can [`read`](crate::Reg::read) this register and get [`wifi_pll_cfg12::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wifi_pll_cfg12::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct WifiPllCfg12Spec;
impl crate::RegisterSpec for WifiPllCfg12Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`wifi_pll_cfg12::R`](R) reader structure"]
impl crate::Readable for WifiPllCfg12Spec {}
#[doc = "`write(|w| ..)` method takes [`wifi_pll_cfg12::W`](W) writer structure"]
impl crate::Writable for WifiPllCfg12Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets wifi_pll_cfg12 to value 0x1722_8000"]
impl crate::Resettable for WifiPllCfg12Spec {
    const RESET_VALUE: u32 = 0x1722_8000;
}
