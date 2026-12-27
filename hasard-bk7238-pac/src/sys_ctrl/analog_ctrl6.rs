#[doc = "Register `analog_ctrl6` reader"]
pub type R = crate::R<AnalogCtrl6Spec>;
#[doc = "Register `analog_ctrl6` writer"]
pub type W = crate::W<AnalogCtrl6Spec>;
#[doc = "Field `dpll_reset` reader - "]
pub type DpllResetR = crate::BitReader;
#[doc = "Field `dpll_reset` writer - "]
pub type DpllResetW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `dpll_rp_ctrl_lpf` reader - "]
pub type DpllRpCtrlLpfR = crate::FieldReader;
#[doc = "Field `dpll_rp_ctrl_lpf` writer - "]
pub type DpllRpCtrlLpfW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `dpll_vsel_cal` reader - "]
pub type DpllVselCalR = crate::BitReader;
#[doc = "Field `dpll_vsel_cal` writer - "]
pub type DpllVselCalW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `dpll_kvco_ctrl` reader - "]
pub type DpllKvcoCtrlR = crate::FieldReader;
#[doc = "Field `dpll_kvco_ctrl` writer - "]
pub type DpllKvcoCtrlW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `dpll_clk_ref_loop_sel` reader - "]
pub type DpllClkRefLoopSelR = crate::BitReader;
#[doc = "Field `dpll_clk_ref_loop_sel` writer - "]
pub type DpllClkRefLoopSelW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `dpll_spi_trigger` reader - "]
pub type DpllSpiTriggerR = crate::BitReader;
#[doc = "Field `dpll_spi_trigger` writer - "]
pub type DpllSpiTriggerW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `dpll_dpll_vco_band_manual_en` reader - "]
pub type DpllDpllVcoBandManualEnR = crate::BitReader;
#[doc = "Field `dpll_dpll_vco_band_manual_en` writer - "]
pub type DpllDpllVcoBandManualEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `dpll_charge_pump_cur_ctrl` reader - "]
pub type DpllChargePumpCurCtrlR = crate::FieldReader;
#[doc = "Field `dpll_charge_pump_cur_ctrl` writer - "]
pub type DpllChargePumpCurCtrlW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `dpll_ref_clk_select` reader - "]
pub type DpllRefClkSelectR = crate::BitReader;
#[doc = "Field `dpll_ref_clk_select` writer - "]
pub type DpllRefClkSelectW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `dpll_xtal26m_clk_audio_en` reader - "]
pub type DpllXtal26mClkAudioEnR = crate::BitReader;
#[doc = "Field `dpll_xtal26m_clk_audio_en` writer - "]
pub type DpllXtal26mClkAudioEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `dpll_clkout_pad_en` reader - "]
pub type DpllClkoutPadEnR = crate::BitReader;
#[doc = "Field `dpll_clkout_pad_en` writer - "]
pub type DpllClkoutPadEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `dpll_divider_ctrl` reader - "]
pub type DpllDividerCtrlR = crate::FieldReader;
#[doc = "Field `dpll_divider_ctrl` writer - "]
pub type DpllDividerCtrlW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `dpll_divider_clk_sel` reader - "]
pub type DpllDividerClkSelR = crate::BitReader;
#[doc = "Field `dpll_divider_clk_sel` writer - "]
pub type DpllDividerClkSelW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `dpll_clk_for_usb_en` reader - "]
pub type DpllClkForUsbEnR = crate::BitReader;
#[doc = "Field `dpll_clk_for_usb_en` writer - "]
pub type DpllClkForUsbEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `dpll_clk_for_audio_en` reader - "]
pub type DpllClkForAudioEnR = crate::BitReader;
#[doc = "Field `dpll_clk_for_audio_en` writer - "]
pub type DpllClkForAudioEnW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn dpll_reset(&self) -> DpllResetR {
        DpllResetR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bits 11:13"]
    #[inline(always)]
    pub fn dpll_rp_ctrl_lpf(&self) -> DpllRpCtrlLpfR {
        DpllRpCtrlLpfR::new(((self.bits >> 11) & 7) as u8)
    }
    #[doc = "Bit 14"]
    #[inline(always)]
    pub fn dpll_vsel_cal(&self) -> DpllVselCalR {
        DpllVselCalR::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bits 15:16"]
    #[inline(always)]
    pub fn dpll_kvco_ctrl(&self) -> DpllKvcoCtrlR {
        DpllKvcoCtrlR::new(((self.bits >> 15) & 3) as u8)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn dpll_clk_ref_loop_sel(&self) -> DpllClkRefLoopSelR {
        DpllClkRefLoopSelR::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18"]
    #[inline(always)]
    pub fn dpll_spi_trigger(&self) -> DpllSpiTriggerR {
        DpllSpiTriggerR::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19"]
    #[inline(always)]
    pub fn dpll_dpll_vco_band_manual_en(&self) -> DpllDpllVcoBandManualEnR {
        DpllDpllVcoBandManualEnR::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bits 20:22"]
    #[inline(always)]
    pub fn dpll_charge_pump_cur_ctrl(&self) -> DpllChargePumpCurCtrlR {
        DpllChargePumpCurCtrlR::new(((self.bits >> 20) & 7) as u8)
    }
    #[doc = "Bit 23"]
    #[inline(always)]
    pub fn dpll_ref_clk_select(&self) -> DpllRefClkSelectR {
        DpllRefClkSelectR::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn dpll_xtal26m_clk_audio_en(&self) -> DpllXtal26mClkAudioEnR {
        DpllXtal26mClkAudioEnR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn dpll_clkout_pad_en(&self) -> DpllClkoutPadEnR {
        DpllClkoutPadEnR::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bits 26:28"]
    #[inline(always)]
    pub fn dpll_divider_ctrl(&self) -> DpllDividerCtrlR {
        DpllDividerCtrlR::new(((self.bits >> 26) & 7) as u8)
    }
    #[doc = "Bit 29"]
    #[inline(always)]
    pub fn dpll_divider_clk_sel(&self) -> DpllDividerClkSelR {
        DpllDividerClkSelR::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30"]
    #[inline(always)]
    pub fn dpll_clk_for_usb_en(&self) -> DpllClkForUsbEnR {
        DpllClkForUsbEnR::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn dpll_clk_for_audio_en(&self) -> DpllClkForAudioEnR {
        DpllClkForAudioEnR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn dpll_reset(&mut self) -> DpllResetW<'_, AnalogCtrl6Spec> {
        DpllResetW::new(self, 3)
    }
    #[doc = "Bits 11:13"]
    #[inline(always)]
    pub fn dpll_rp_ctrl_lpf(&mut self) -> DpllRpCtrlLpfW<'_, AnalogCtrl6Spec> {
        DpllRpCtrlLpfW::new(self, 11)
    }
    #[doc = "Bit 14"]
    #[inline(always)]
    pub fn dpll_vsel_cal(&mut self) -> DpllVselCalW<'_, AnalogCtrl6Spec> {
        DpllVselCalW::new(self, 14)
    }
    #[doc = "Bits 15:16"]
    #[inline(always)]
    pub fn dpll_kvco_ctrl(&mut self) -> DpllKvcoCtrlW<'_, AnalogCtrl6Spec> {
        DpllKvcoCtrlW::new(self, 15)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn dpll_clk_ref_loop_sel(&mut self) -> DpllClkRefLoopSelW<'_, AnalogCtrl6Spec> {
        DpllClkRefLoopSelW::new(self, 17)
    }
    #[doc = "Bit 18"]
    #[inline(always)]
    pub fn dpll_spi_trigger(&mut self) -> DpllSpiTriggerW<'_, AnalogCtrl6Spec> {
        DpllSpiTriggerW::new(self, 18)
    }
    #[doc = "Bit 19"]
    #[inline(always)]
    pub fn dpll_dpll_vco_band_manual_en(&mut self) -> DpllDpllVcoBandManualEnW<'_, AnalogCtrl6Spec> {
        DpllDpllVcoBandManualEnW::new(self, 19)
    }
    #[doc = "Bits 20:22"]
    #[inline(always)]
    pub fn dpll_charge_pump_cur_ctrl(&mut self) -> DpllChargePumpCurCtrlW<'_, AnalogCtrl6Spec> {
        DpllChargePumpCurCtrlW::new(self, 20)
    }
    #[doc = "Bit 23"]
    #[inline(always)]
    pub fn dpll_ref_clk_select(&mut self) -> DpllRefClkSelectW<'_, AnalogCtrl6Spec> {
        DpllRefClkSelectW::new(self, 23)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn dpll_xtal26m_clk_audio_en(&mut self) -> DpllXtal26mClkAudioEnW<'_, AnalogCtrl6Spec> {
        DpllXtal26mClkAudioEnW::new(self, 24)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn dpll_clkout_pad_en(&mut self) -> DpllClkoutPadEnW<'_, AnalogCtrl6Spec> {
        DpllClkoutPadEnW::new(self, 25)
    }
    #[doc = "Bits 26:28"]
    #[inline(always)]
    pub fn dpll_divider_ctrl(&mut self) -> DpllDividerCtrlW<'_, AnalogCtrl6Spec> {
        DpllDividerCtrlW::new(self, 26)
    }
    #[doc = "Bit 29"]
    #[inline(always)]
    pub fn dpll_divider_clk_sel(&mut self) -> DpllDividerClkSelW<'_, AnalogCtrl6Spec> {
        DpllDividerClkSelW::new(self, 29)
    }
    #[doc = "Bit 30"]
    #[inline(always)]
    pub fn dpll_clk_for_usb_en(&mut self) -> DpllClkForUsbEnW<'_, AnalogCtrl6Spec> {
        DpllClkForUsbEnW::new(self, 30)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn dpll_clk_for_audio_en(&mut self) -> DpllClkForAudioEnW<'_, AnalogCtrl6Spec> {
        DpllClkForAudioEnW::new(self, 31)
    }
}
#[doc = "analog_ctrl6 register\n\nYou can [`read`](crate::Reg::read) this register and get [`analog_ctrl6::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`analog_ctrl6::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct AnalogCtrl6Spec;
impl crate::RegisterSpec for AnalogCtrl6Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`analog_ctrl6::R`](R) reader structure"]
impl crate::Readable for AnalogCtrl6Spec {}
#[doc = "`write(|w| ..)` method takes [`analog_ctrl6::W`](W) writer structure"]
impl crate::Writable for AnalogCtrl6Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets analog_ctrl6 to value 0"]
impl crate::Resettable for AnalogCtrl6Spec {}
