#[doc = "Register `wifi_pll_cfg13` reader"]
pub type R = crate::R<WifiPllCfg13Spec>;
#[doc = "Register `wifi_pll_cfg13` writer"]
pub type W = crate::W<WifiPllCfg13Spec>;
#[doc = "Field `sscdiv_ssc_cnt` reader - "]
pub type SscdivSscCntR = crate::FieldReader<u16>;
#[doc = "Field `sscdiv_ssc_cnt` writer - "]
pub type SscdivSscCntW<'a, REG> = crate::FieldWriter<'a, REG, 9, u16>;
#[doc = "Field `sscdiv_ssc_start` reader - "]
pub type SscdivSscStartR = crate::BitReader;
#[doc = "Field `sscdiv_ssc_start` writer - "]
pub type SscdivSscStartW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `sscdiv_ssc_start_gate_en` reader - "]
pub type SscdivSscStartGateEnR = crate::BitReader;
#[doc = "Field `sscdiv_ssc_start_gate_en` writer - "]
pub type SscdivSscStartGateEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `sscdiv_ssc_gain` reader - "]
pub type SscdivSscGainR = crate::FieldReader;
#[doc = "Field `sscdiv_ssc_gain` writer - "]
pub type SscdivSscGainW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `sscdiv_ssc_en` reader - "]
pub type SscdivSscEnR = crate::BitReader;
#[doc = "Field `sscdiv_ssc_en` writer - "]
pub type SscdivSscEnW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:8"]
    #[inline(always)]
    pub fn sscdiv_ssc_cnt(&self) -> SscdivSscCntR {
        SscdivSscCntR::new((self.bits & 0x01ff) as u16)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn sscdiv_ssc_start(&self) -> SscdivSscStartR {
        SscdivSscStartR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn sscdiv_ssc_start_gate_en(&self) -> SscdivSscStartGateEnR {
        SscdivSscStartGateEnR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bits 12:14"]
    #[inline(always)]
    pub fn sscdiv_ssc_gain(&self) -> SscdivSscGainR {
        SscdivSscGainR::new(((self.bits >> 12) & 7) as u8)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn sscdiv_ssc_en(&self) -> SscdivSscEnR {
        SscdivSscEnR::new(((self.bits >> 16) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:8"]
    #[inline(always)]
    pub fn sscdiv_ssc_cnt(&mut self) -> SscdivSscCntW<'_, WifiPllCfg13Spec> {
        SscdivSscCntW::new(self, 0)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn sscdiv_ssc_start(&mut self) -> SscdivSscStartW<'_, WifiPllCfg13Spec> {
        SscdivSscStartW::new(self, 9)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn sscdiv_ssc_start_gate_en(&mut self) -> SscdivSscStartGateEnW<'_, WifiPllCfg13Spec> {
        SscdivSscStartGateEnW::new(self, 10)
    }
    #[doc = "Bits 12:14"]
    #[inline(always)]
    pub fn sscdiv_ssc_gain(&mut self) -> SscdivSscGainW<'_, WifiPllCfg13Spec> {
        SscdivSscGainW::new(self, 12)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn sscdiv_ssc_en(&mut self) -> SscdivSscEnW<'_, WifiPllCfg13Spec> {
        SscdivSscEnW::new(self, 16)
    }
}
#[doc = "wifi_pll_cfg13 register\n\nYou can [`read`](crate::Reg::read) this register and get [`wifi_pll_cfg13::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wifi_pll_cfg13::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct WifiPllCfg13Spec;
impl crate::RegisterSpec for WifiPllCfg13Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`wifi_pll_cfg13::R`](R) reader structure"]
impl crate::Readable for WifiPllCfg13Spec {}
#[doc = "`write(|w| ..)` method takes [`wifi_pll_cfg13::W`](W) writer structure"]
impl crate::Writable for WifiPllCfg13Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets wifi_pll_cfg13 to value 0x23e0"]
impl crate::Resettable for WifiPllCfg13Spec {
    const RESET_VALUE: u32 = 0x23e0;
}
