#[doc = "Register `wifi_pll_cfg10` reader"]
pub type R = crate::R<WifiPllCfg10Spec>;
#[doc = "Register `wifi_pll_cfg10` writer"]
pub type W = crate::W<WifiPllCfg10Spec>;
#[doc = "Field `usbpll_sdmin` reader - "]
pub type UsbpllSdminR = crate::FieldReader<u32>;
#[doc = "Field `usbpll_sdmin` writer - "]
pub type UsbpllSdminW<'a, REG> = crate::FieldWriter<'a, REG, 19, u32>;
#[doc = "Field `usbpll_sdm_bypass` reader - "]
pub type UsbpllSdmBypassR = crate::BitReader;
#[doc = "Field `usbpll_sdm_bypass` writer - "]
pub type UsbpllSdmBypassW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `usbpll_sdm_order_sel` reader - "]
pub type UsbpllSdmOrderSelR = crate::BitReader;
#[doc = "Field `usbpll_sdm_order_sel` writer - "]
pub type UsbpllSdmOrderSelW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `usbpll_sdm_sig_dith_sel` reader - "]
pub type UsbpllSdmSigDithSelR = crate::FieldReader;
#[doc = "Field `usbpll_sdm_sig_dith_sel` writer - "]
pub type UsbpllSdmSigDithSelW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `usbpll_div2_en` reader - "]
pub type UsbpllDiv2EnR = crate::BitReader;
#[doc = "Field `usbpll_div2_en` writer - "]
pub type UsbpllDiv2EnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `usbpll_clkout_en` reader - "]
pub type UsbpllClkoutEnR = crate::BitReader;
#[doc = "Field `usbpll_clkout_en` writer - "]
pub type UsbpllClkoutEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `usbpll_sel_sample_clk` reader - "]
pub type UsbpllSelSampleClkR = crate::FieldReader;
#[doc = "Field `usbpll_sel_sample_clk` writer - "]
pub type UsbpllSelSampleClkW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `usbpll_rstb` reader - "]
pub type UsbpllRstbR = crate::BitReader;
#[doc = "Field `usbpll_rstb` writer - "]
pub type UsbpllRstbW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pu_usbpll_mmdiv` reader - "]
pub type PuUsbpllMmdivR = crate::BitReader;
#[doc = "Field `pu_usbpll_mmdiv` writer - "]
pub type PuUsbpllMmdivW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:18"]
    #[inline(always)]
    pub fn usbpll_sdmin(&self) -> UsbpllSdminR {
        UsbpllSdminR::new(self.bits & 0x0007_ffff)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn usbpll_sdm_bypass(&self) -> UsbpllSdmBypassR {
        UsbpllSdmBypassR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn usbpll_sdm_order_sel(&self) -> UsbpllSdmOrderSelR {
        UsbpllSdmOrderSelR::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bits 22:23"]
    #[inline(always)]
    pub fn usbpll_sdm_sig_dith_sel(&self) -> UsbpllSdmSigDithSelR {
        UsbpllSdmSigDithSelR::new(((self.bits >> 22) & 3) as u8)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn usbpll_div2_en(&self) -> UsbpllDiv2EnR {
        UsbpllDiv2EnR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn usbpll_clkout_en(&self) -> UsbpllClkoutEnR {
        UsbpllClkoutEnR::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bits 26:27"]
    #[inline(always)]
    pub fn usbpll_sel_sample_clk(&self) -> UsbpllSelSampleClkR {
        UsbpllSelSampleClkR::new(((self.bits >> 26) & 3) as u8)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn usbpll_rstb(&self) -> UsbpllRstbR {
        UsbpllRstbR::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29"]
    #[inline(always)]
    pub fn pu_usbpll_mmdiv(&self) -> PuUsbpllMmdivR {
        PuUsbpllMmdivR::new(((self.bits >> 29) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:18"]
    #[inline(always)]
    pub fn usbpll_sdmin(&mut self) -> UsbpllSdminW<'_, WifiPllCfg10Spec> {
        UsbpllSdminW::new(self, 0)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn usbpll_sdm_bypass(&mut self) -> UsbpllSdmBypassW<'_, WifiPllCfg10Spec> {
        UsbpllSdmBypassW::new(self, 20)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn usbpll_sdm_order_sel(&mut self) -> UsbpllSdmOrderSelW<'_, WifiPllCfg10Spec> {
        UsbpllSdmOrderSelW::new(self, 21)
    }
    #[doc = "Bits 22:23"]
    #[inline(always)]
    pub fn usbpll_sdm_sig_dith_sel(&mut self) -> UsbpllSdmSigDithSelW<'_, WifiPllCfg10Spec> {
        UsbpllSdmSigDithSelW::new(self, 22)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn usbpll_div2_en(&mut self) -> UsbpllDiv2EnW<'_, WifiPllCfg10Spec> {
        UsbpllDiv2EnW::new(self, 24)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn usbpll_clkout_en(&mut self) -> UsbpllClkoutEnW<'_, WifiPllCfg10Spec> {
        UsbpllClkoutEnW::new(self, 25)
    }
    #[doc = "Bits 26:27"]
    #[inline(always)]
    pub fn usbpll_sel_sample_clk(&mut self) -> UsbpllSelSampleClkW<'_, WifiPllCfg10Spec> {
        UsbpllSelSampleClkW::new(self, 26)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn usbpll_rstb(&mut self) -> UsbpllRstbW<'_, WifiPllCfg10Spec> {
        UsbpllRstbW::new(self, 28)
    }
    #[doc = "Bit 29"]
    #[inline(always)]
    pub fn pu_usbpll_mmdiv(&mut self) -> PuUsbpllMmdivW<'_, WifiPllCfg10Spec> {
        PuUsbpllMmdivW::new(self, 29)
    }
}
#[doc = "wifi_pll_cfg10 register\n\nYou can [`read`](crate::Reg::read) this register and get [`wifi_pll_cfg10::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wifi_pll_cfg10::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct WifiPllCfg10Spec;
impl crate::RegisterSpec for WifiPllCfg10Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`wifi_pll_cfg10::R`](R) reader structure"]
impl crate::Readable for WifiPllCfg10Spec {}
#[doc = "`write(|w| ..)` method takes [`wifi_pll_cfg10::W`](W) writer structure"]
impl crate::Writable for WifiPllCfg10Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets wifi_pll_cfg10 to value 0x1722_8000"]
impl crate::Resettable for WifiPllCfg10Spec {
    const RESET_VALUE: u32 = 0x1722_8000;
}
