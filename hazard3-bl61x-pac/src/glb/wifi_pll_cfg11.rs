#[doc = "Register `wifi_pll_cfg11` reader"]
pub type R = crate::R<WifiPllCfg11Spec>;
#[doc = "Register `wifi_pll_cfg11` writer"]
pub type W = crate::W<WifiPllCfg11Spec>;
#[doc = "Field `usbpll_ssc_cnt` reader - "]
pub type UsbpllSscCntR = crate::FieldReader<u16>;
#[doc = "Field `usbpll_ssc_cnt` writer - "]
pub type UsbpllSscCntW<'a, REG> = crate::FieldWriter<'a, REG, 9, u16>;
#[doc = "Field `usbpll_ssc_start` reader - "]
pub type UsbpllSscStartR = crate::BitReader;
#[doc = "Field `usbpll_ssc_start` writer - "]
pub type UsbpllSscStartW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `usbpll_ssc_start_gate_en` reader - "]
pub type UsbpllSscStartGateEnR = crate::BitReader;
#[doc = "Field `usbpll_ssc_start_gate_en` writer - "]
pub type UsbpllSscStartGateEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `usbpll_ssc_gain` reader - "]
pub type UsbpllSscGainR = crate::FieldReader;
#[doc = "Field `usbpll_ssc_gain` writer - "]
pub type UsbpllSscGainW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `usbpll_ssc_en` reader - "]
pub type UsbpllSscEnR = crate::BitReader;
#[doc = "Field `usbpll_ssc_en` writer - "]
pub type UsbpllSscEnW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:8"]
    #[inline(always)]
    pub fn usbpll_ssc_cnt(&self) -> UsbpllSscCntR {
        UsbpllSscCntR::new((self.bits & 0x01ff) as u16)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn usbpll_ssc_start(&self) -> UsbpllSscStartR {
        UsbpllSscStartR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn usbpll_ssc_start_gate_en(&self) -> UsbpllSscStartGateEnR {
        UsbpllSscStartGateEnR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bits 12:14"]
    #[inline(always)]
    pub fn usbpll_ssc_gain(&self) -> UsbpllSscGainR {
        UsbpllSscGainR::new(((self.bits >> 12) & 7) as u8)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn usbpll_ssc_en(&self) -> UsbpllSscEnR {
        UsbpllSscEnR::new(((self.bits >> 16) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:8"]
    #[inline(always)]
    pub fn usbpll_ssc_cnt(&mut self) -> UsbpllSscCntW<'_, WifiPllCfg11Spec> {
        UsbpllSscCntW::new(self, 0)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn usbpll_ssc_start(&mut self) -> UsbpllSscStartW<'_, WifiPllCfg11Spec> {
        UsbpllSscStartW::new(self, 9)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn usbpll_ssc_start_gate_en(&mut self) -> UsbpllSscStartGateEnW<'_, WifiPllCfg11Spec> {
        UsbpllSscStartGateEnW::new(self, 10)
    }
    #[doc = "Bits 12:14"]
    #[inline(always)]
    pub fn usbpll_ssc_gain(&mut self) -> UsbpllSscGainW<'_, WifiPllCfg11Spec> {
        UsbpllSscGainW::new(self, 12)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn usbpll_ssc_en(&mut self) -> UsbpllSscEnW<'_, WifiPllCfg11Spec> {
        UsbpllSscEnW::new(self, 16)
    }
}
#[doc = "wifi_pll_cfg11 register\n\nYou can [`read`](crate::Reg::read) this register and get [`wifi_pll_cfg11::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wifi_pll_cfg11::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct WifiPllCfg11Spec;
impl crate::RegisterSpec for WifiPllCfg11Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`wifi_pll_cfg11::R`](R) reader structure"]
impl crate::Readable for WifiPllCfg11Spec {}
#[doc = "`write(|w| ..)` method takes [`wifi_pll_cfg11::W`](W) writer structure"]
impl crate::Writable for WifiPllCfg11Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets wifi_pll_cfg11 to value 0x32f0"]
impl crate::Resettable for WifiPllCfg11Spec {
    const RESET_VALUE: u32 = 0x32f0;
}
