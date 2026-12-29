#[doc = "Register `LOW_POWER_ST` reader"]
pub type R = crate::R<LowPowerStSpec>;
#[doc = "Field `XPD_ROM0` reader - rom0 power down"]
pub type XpdRom0R = crate::BitReader;
#[doc = "Field `XPD_DIG_DCDC` reader - External DCDC power down"]
pub type XpdDigDcdcR = crate::BitReader;
#[doc = "Field `PERI_ISO` reader - rtc peripheral iso"]
pub type PeriIsoR = crate::BitReader;
#[doc = "Field `XPD_RTC_PERI` reader - rtc peripheral power down"]
pub type XpdRtcPeriR = crate::BitReader;
#[doc = "Field `WIFI_ISO` reader - wifi iso"]
pub type WifiIsoR = crate::BitReader;
#[doc = "Field `XPD_WIFI` reader - wifi wrap power down"]
pub type XpdWifiR = crate::BitReader;
#[doc = "Field `DIG_ISO` reader - digital wrap iso"]
pub type DigIsoR = crate::BitReader;
#[doc = "Field `XPD_DIG` reader - digital wrap power down"]
pub type XpdDigR = crate::BitReader;
#[doc = "Field `TOUCH_STATE_START` reader - touch should start to work"]
pub type TouchStateStartR = crate::BitReader;
#[doc = "Field `TOUCH_STATE_SWITCH` reader - touch is about to working. Switch rtc main state"]
pub type TouchStateSwitchR = crate::BitReader;
#[doc = "Field `TOUCH_STATE_SLP` reader - touch is in sleep state"]
pub type TouchStateSlpR = crate::BitReader;
#[doc = "Field `TOUCH_STATE_DONE` reader - touch is done"]
pub type TouchStateDoneR = crate::BitReader;
#[doc = "Field `COCPU_STATE_START` reader - ulp/cocpu should start to work"]
pub type CocpuStateStartR = crate::BitReader;
#[doc = "Field `COCPU_STATE_SWITCH` reader - ulp/cocpu is about to working. Switch rtc main state"]
pub type CocpuStateSwitchR = crate::BitReader;
#[doc = "Field `COCPU_STATE_SLP` reader - ulp/cocpu is in sleep state"]
pub type CocpuStateSlpR = crate::BitReader;
#[doc = "Field `COCPU_STATE_DONE` reader - ulp/cocpu is done"]
pub type CocpuStateDoneR = crate::BitReader;
#[doc = "Field `MAIN_STATE_XTAL_ISO` reader - no use any more"]
pub type MainStateXtalIsoR = crate::BitReader;
#[doc = "Field `MAIN_STATE_PLL_ON` reader - rtc main state machine is in states that pll should be running"]
pub type MainStatePllOnR = crate::BitReader;
#[doc = "Field `RDY_FOR_WAKEUP` reader - rtc is ready to receive wake up trigger from wake up source"]
pub type RdyForWakeupR = crate::BitReader;
#[doc = "Field `MAIN_STATE_WAIT_END` reader - rtc main state machine has been waited for some cycles"]
pub type MainStateWaitEndR = crate::BitReader;
#[doc = "Field `IN_WAKEUP_STATE` reader - rtc main state machine is in the states of wakeup process"]
pub type InWakeupStateR = crate::BitReader;
#[doc = "Field `IN_LOW_POWER_STATE` reader - rtc main state machine is in the states of low power"]
pub type InLowPowerStateR = crate::BitReader;
#[doc = "Field `MAIN_STATE_IN_WAIT_8M` reader - rtc main state machine is in wait 8m state"]
pub type MainStateInWait8mR = crate::BitReader;
#[doc = "Field `MAIN_STATE_IN_WAIT_PLL` reader - rtc main state machine is in wait pll state"]
pub type MainStateInWaitPllR = crate::BitReader;
#[doc = "Field `MAIN_STATE_IN_WAIT_XTL` reader - rtc main state machine is in wait xtal state"]
pub type MainStateInWaitXtlR = crate::BitReader;
#[doc = "Field `MAIN_STATE_IN_SLP` reader - rtc main state machine is in sleep state"]
pub type MainStateInSlpR = crate::BitReader;
#[doc = "Field `MAIN_STATE_IN_IDLE` reader - rtc main state machine is in idle state"]
pub type MainStateInIdleR = crate::BitReader;
#[doc = "Field `MAIN_STATE` reader - rtc main state machine status"]
pub type MainStateR = crate::FieldReader;
impl R {
    #[doc = "Bit 0 - rom0 power down"]
    #[inline(always)]
    pub fn xpd_rom0(&self) -> XpdRom0R {
        XpdRom0R::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 2 - External DCDC power down"]
    #[inline(always)]
    pub fn xpd_dig_dcdc(&self) -> XpdDigDcdcR {
        XpdDigDcdcR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - rtc peripheral iso"]
    #[inline(always)]
    pub fn peri_iso(&self) -> PeriIsoR {
        PeriIsoR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - rtc peripheral power down"]
    #[inline(always)]
    pub fn xpd_rtc_peri(&self) -> XpdRtcPeriR {
        XpdRtcPeriR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - wifi iso"]
    #[inline(always)]
    pub fn wifi_iso(&self) -> WifiIsoR {
        WifiIsoR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - wifi wrap power down"]
    #[inline(always)]
    pub fn xpd_wifi(&self) -> XpdWifiR {
        XpdWifiR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - digital wrap iso"]
    #[inline(always)]
    pub fn dig_iso(&self) -> DigIsoR {
        DigIsoR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - digital wrap power down"]
    #[inline(always)]
    pub fn xpd_dig(&self) -> XpdDigR {
        XpdDigR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - touch should start to work"]
    #[inline(always)]
    pub fn touch_state_start(&self) -> TouchStateStartR {
        TouchStateStartR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - touch is about to working. Switch rtc main state"]
    #[inline(always)]
    pub fn touch_state_switch(&self) -> TouchStateSwitchR {
        TouchStateSwitchR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - touch is in sleep state"]
    #[inline(always)]
    pub fn touch_state_slp(&self) -> TouchStateSlpR {
        TouchStateSlpR::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - touch is done"]
    #[inline(always)]
    pub fn touch_state_done(&self) -> TouchStateDoneR {
        TouchStateDoneR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - ulp/cocpu should start to work"]
    #[inline(always)]
    pub fn cocpu_state_start(&self) -> CocpuStateStartR {
        CocpuStateStartR::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - ulp/cocpu is about to working. Switch rtc main state"]
    #[inline(always)]
    pub fn cocpu_state_switch(&self) -> CocpuStateSwitchR {
        CocpuStateSwitchR::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - ulp/cocpu is in sleep state"]
    #[inline(always)]
    pub fn cocpu_state_slp(&self) -> CocpuStateSlpR {
        CocpuStateSlpR::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - ulp/cocpu is done"]
    #[inline(always)]
    pub fn cocpu_state_done(&self) -> CocpuStateDoneR {
        CocpuStateDoneR::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - no use any more"]
    #[inline(always)]
    pub fn main_state_xtal_iso(&self) -> MainStateXtalIsoR {
        MainStateXtalIsoR::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - rtc main state machine is in states that pll should be running"]
    #[inline(always)]
    pub fn main_state_pll_on(&self) -> MainStatePllOnR {
        MainStatePllOnR::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - rtc is ready to receive wake up trigger from wake up source"]
    #[inline(always)]
    pub fn rdy_for_wakeup(&self) -> RdyForWakeupR {
        RdyForWakeupR::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - rtc main state machine has been waited for some cycles"]
    #[inline(always)]
    pub fn main_state_wait_end(&self) -> MainStateWaitEndR {
        MainStateWaitEndR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - rtc main state machine is in the states of wakeup process"]
    #[inline(always)]
    pub fn in_wakeup_state(&self) -> InWakeupStateR {
        InWakeupStateR::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - rtc main state machine is in the states of low power"]
    #[inline(always)]
    pub fn in_low_power_state(&self) -> InLowPowerStateR {
        InLowPowerStateR::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - rtc main state machine is in wait 8m state"]
    #[inline(always)]
    pub fn main_state_in_wait_8m(&self) -> MainStateInWait8mR {
        MainStateInWait8mR::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - rtc main state machine is in wait pll state"]
    #[inline(always)]
    pub fn main_state_in_wait_pll(&self) -> MainStateInWaitPllR {
        MainStateInWaitPllR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - rtc main state machine is in wait xtal state"]
    #[inline(always)]
    pub fn main_state_in_wait_xtl(&self) -> MainStateInWaitXtlR {
        MainStateInWaitXtlR::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - rtc main state machine is in sleep state"]
    #[inline(always)]
    pub fn main_state_in_slp(&self) -> MainStateInSlpR {
        MainStateInSlpR::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - rtc main state machine is in idle state"]
    #[inline(always)]
    pub fn main_state_in_idle(&self) -> MainStateInIdleR {
        MainStateInIdleR::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bits 28:31 - rtc main state machine status"]
    #[inline(always)]
    pub fn main_state(&self) -> MainStateR {
        MainStateR::new(((self.bits >> 28) & 0x0f) as u8)
    }
}
#[doc = "rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`low_power_st::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct LowPowerStSpec;
impl crate::RegisterSpec for LowPowerStSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`low_power_st::R`](R) reader structure"]
impl crate::Readable for LowPowerStSpec {}
#[doc = "`reset()` method sets LOW_POWER_ST to value 0"]
impl crate::Resettable for LowPowerStSpec {}
