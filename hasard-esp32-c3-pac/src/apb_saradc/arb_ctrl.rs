#[doc = "Register `ARB_CTRL` reader"]
pub type R = crate::R<ArbCtrlSpec>;
#[doc = "Register `ARB_CTRL` writer"]
pub type W = crate::W<ArbCtrlSpec>;
#[doc = "Field `ADC_ARB_APB_FORCE` reader - adc2 arbiter force to enableapb controller"]
pub type AdcArbApbForceR = crate::BitReader;
#[doc = "Field `ADC_ARB_APB_FORCE` writer - adc2 arbiter force to enableapb controller"]
pub type AdcArbApbForceW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ADC_ARB_RTC_FORCE` reader - adc2 arbiter force to enable rtc controller"]
pub type AdcArbRtcForceR = crate::BitReader;
#[doc = "Field `ADC_ARB_RTC_FORCE` writer - adc2 arbiter force to enable rtc controller"]
pub type AdcArbRtcForceW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ADC_ARB_WIFI_FORCE` reader - adc2 arbiter force to enable wifi controller"]
pub type AdcArbWifiForceR = crate::BitReader;
#[doc = "Field `ADC_ARB_WIFI_FORCE` writer - adc2 arbiter force to enable wifi controller"]
pub type AdcArbWifiForceW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ADC_ARB_GRANT_FORCE` reader - adc2 arbiter force grant"]
pub type AdcArbGrantForceR = crate::BitReader;
#[doc = "Field `ADC_ARB_GRANT_FORCE` writer - adc2 arbiter force grant"]
pub type AdcArbGrantForceW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ADC_ARB_APB_PRIORITY` reader - Set adc2 arbiterapb priority"]
pub type AdcArbApbPriorityR = crate::FieldReader;
#[doc = "Field `ADC_ARB_APB_PRIORITY` writer - Set adc2 arbiterapb priority"]
pub type AdcArbApbPriorityW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `ADC_ARB_RTC_PRIORITY` reader - Set adc2 arbiter rtc priority"]
pub type AdcArbRtcPriorityR = crate::FieldReader;
#[doc = "Field `ADC_ARB_RTC_PRIORITY` writer - Set adc2 arbiter rtc priority"]
pub type AdcArbRtcPriorityW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `ADC_ARB_WIFI_PRIORITY` reader - Set adc2 arbiter wifi priority"]
pub type AdcArbWifiPriorityR = crate::FieldReader;
#[doc = "Field `ADC_ARB_WIFI_PRIORITY` writer - Set adc2 arbiter wifi priority"]
pub type AdcArbWifiPriorityW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `ADC_ARB_FIX_PRIORITY` reader - adc2 arbiter uses fixed priority"]
pub type AdcArbFixPriorityR = crate::BitReader;
#[doc = "Field `ADC_ARB_FIX_PRIORITY` writer - adc2 arbiter uses fixed priority"]
pub type AdcArbFixPriorityW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 2 - adc2 arbiter force to enableapb controller"]
    #[inline(always)]
    pub fn adc_arb_apb_force(&self) -> AdcArbApbForceR {
        AdcArbApbForceR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - adc2 arbiter force to enable rtc controller"]
    #[inline(always)]
    pub fn adc_arb_rtc_force(&self) -> AdcArbRtcForceR {
        AdcArbRtcForceR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - adc2 arbiter force to enable wifi controller"]
    #[inline(always)]
    pub fn adc_arb_wifi_force(&self) -> AdcArbWifiForceR {
        AdcArbWifiForceR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - adc2 arbiter force grant"]
    #[inline(always)]
    pub fn adc_arb_grant_force(&self) -> AdcArbGrantForceR {
        AdcArbGrantForceR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bits 6:7 - Set adc2 arbiterapb priority"]
    #[inline(always)]
    pub fn adc_arb_apb_priority(&self) -> AdcArbApbPriorityR {
        AdcArbApbPriorityR::new(((self.bits >> 6) & 3) as u8)
    }
    #[doc = "Bits 8:9 - Set adc2 arbiter rtc priority"]
    #[inline(always)]
    pub fn adc_arb_rtc_priority(&self) -> AdcArbRtcPriorityR {
        AdcArbRtcPriorityR::new(((self.bits >> 8) & 3) as u8)
    }
    #[doc = "Bits 10:11 - Set adc2 arbiter wifi priority"]
    #[inline(always)]
    pub fn adc_arb_wifi_priority(&self) -> AdcArbWifiPriorityR {
        AdcArbWifiPriorityR::new(((self.bits >> 10) & 3) as u8)
    }
    #[doc = "Bit 12 - adc2 arbiter uses fixed priority"]
    #[inline(always)]
    pub fn adc_arb_fix_priority(&self) -> AdcArbFixPriorityR {
        AdcArbFixPriorityR::new(((self.bits >> 12) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 2 - adc2 arbiter force to enableapb controller"]
    #[inline(always)]
    pub fn adc_arb_apb_force(&mut self) -> AdcArbApbForceW<'_, ArbCtrlSpec> {
        AdcArbApbForceW::new(self, 2)
    }
    #[doc = "Bit 3 - adc2 arbiter force to enable rtc controller"]
    #[inline(always)]
    pub fn adc_arb_rtc_force(&mut self) -> AdcArbRtcForceW<'_, ArbCtrlSpec> {
        AdcArbRtcForceW::new(self, 3)
    }
    #[doc = "Bit 4 - adc2 arbiter force to enable wifi controller"]
    #[inline(always)]
    pub fn adc_arb_wifi_force(&mut self) -> AdcArbWifiForceW<'_, ArbCtrlSpec> {
        AdcArbWifiForceW::new(self, 4)
    }
    #[doc = "Bit 5 - adc2 arbiter force grant"]
    #[inline(always)]
    pub fn adc_arb_grant_force(&mut self) -> AdcArbGrantForceW<'_, ArbCtrlSpec> {
        AdcArbGrantForceW::new(self, 5)
    }
    #[doc = "Bits 6:7 - Set adc2 arbiterapb priority"]
    #[inline(always)]
    pub fn adc_arb_apb_priority(&mut self) -> AdcArbApbPriorityW<'_, ArbCtrlSpec> {
        AdcArbApbPriorityW::new(self, 6)
    }
    #[doc = "Bits 8:9 - Set adc2 arbiter rtc priority"]
    #[inline(always)]
    pub fn adc_arb_rtc_priority(&mut self) -> AdcArbRtcPriorityW<'_, ArbCtrlSpec> {
        AdcArbRtcPriorityW::new(self, 8)
    }
    #[doc = "Bits 10:11 - Set adc2 arbiter wifi priority"]
    #[inline(always)]
    pub fn adc_arb_wifi_priority(&mut self) -> AdcArbWifiPriorityW<'_, ArbCtrlSpec> {
        AdcArbWifiPriorityW::new(self, 10)
    }
    #[doc = "Bit 12 - adc2 arbiter uses fixed priority"]
    #[inline(always)]
    pub fn adc_arb_fix_priority(&mut self) -> AdcArbFixPriorityW<'_, ArbCtrlSpec> {
        AdcArbFixPriorityW::new(self, 12)
    }
}
#[doc = "digital saradc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`arb_ctrl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`arb_ctrl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ArbCtrlSpec;
impl crate::RegisterSpec for ArbCtrlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`arb_ctrl::R`](R) reader structure"]
impl crate::Readable for ArbCtrlSpec {}
#[doc = "`write(|w| ..)` method takes [`arb_ctrl::W`](W) writer structure"]
impl crate::Writable for ArbCtrlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ARB_CTRL to value 0x0900"]
impl crate::Resettable for ArbCtrlSpec {
    const RESET_VALUE: u32 = 0x0900;
}
