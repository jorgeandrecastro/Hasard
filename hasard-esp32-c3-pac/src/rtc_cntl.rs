#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    options0: Options0,
    slp_timer0: SlpTimer0,
    slp_timer1: SlpTimer1,
    time_update: TimeUpdate,
    time_low0: TimeLow0,
    time_high0: TimeHigh0,
    state0: State0,
    timer1: Timer1,
    timer2: Timer2,
    timer3: Timer3,
    timer4: Timer4,
    timer5: Timer5,
    timer6: Timer6,
    ana_conf: AnaConf,
    reset_state: ResetState,
    wakeup_state: WakeupState,
    int_ena_rtc: IntEnaRtc,
    int_raw_rtc: IntRawRtc,
    int_st_rtc: IntStRtc,
    int_clr_rtc: IntClrRtc,
    store0: Store0,
    store1: Store1,
    store2: Store2,
    store3: Store3,
    ext_xtl_conf: ExtXtlConf,
    ext_wakeup_conf: ExtWakeupConf,
    slp_reject_conf: SlpRejectConf,
    cpu_period_conf: CpuPeriodConf,
    clk_conf: ClkConf,
    slow_clk_conf: SlowClkConf,
    sdio_conf: SdioConf,
    bias_conf: BiasConf,
    rtc_cntl: RtcCntl,
    pwc: Pwc,
    dig_pwc: DigPwc,
    dig_iso: DigIso,
    wdtconfig0: Wdtconfig0,
    wdtconfig1: Wdtconfig1,
    wdtconfig2: Wdtconfig2,
    wdtconfig3: Wdtconfig3,
    wdtconfig4: Wdtconfig4,
    wdtfeed: Wdtfeed,
    wdtwprotect: Wdtwprotect,
    swd_conf: SwdConf,
    swd_wprotect: SwdWprotect,
    sw_cpu_stall: SwCpuStall,
    store4: Store4,
    store5: Store5,
    store6: Store6,
    store7: Store7,
    low_power_st: LowPowerSt,
    diag0: Diag0,
    pad_hold: PadHold,
    dig_pad_hold: DigPadHold,
    brown_out: BrownOut,
    time_low1: TimeLow1,
    time_high1: TimeHigh1,
    xtal32k_clk_factor: Xtal32kClkFactor,
    xtal32k_conf: Xtal32kConf,
    usb_conf: UsbConf,
    slp_reject_cause: SlpRejectCause,
    option1: Option1,
    slp_wakeup_cause: SlpWakeupCause,
    ulp_cp_timer_1: UlpCpTimer1,
    int_ena_rtc_w1ts: IntEnaRtcW1ts,
    int_ena_rtc_w1tc: IntEnaRtcW1tc,
    retention_ctrl: RetentionCtrl,
    fib_sel: FibSel,
    gpio_wakeup: GpioWakeup,
    dbg_sel: DbgSel,
    dbg_map: DbgMap,
    sensor_ctrl: SensorCtrl,
    dbg_sar_sel: DbgSarSel,
    pg_ctrl: PgCtrl,
    _reserved74: [u8; 0xd4],
    date: Date,
}
impl RegisterBlock {
    #[doc = "0x00 - rtc configure register"]
    #[inline(always)]
    pub const fn options0(&self) -> &Options0 {
        &self.options0
    }
    #[doc = "0x04 - rtc configure register"]
    #[inline(always)]
    pub const fn slp_timer0(&self) -> &SlpTimer0 {
        &self.slp_timer0
    }
    #[doc = "0x08 - rtc configure register"]
    #[inline(always)]
    pub const fn slp_timer1(&self) -> &SlpTimer1 {
        &self.slp_timer1
    }
    #[doc = "0x0c - rtc configure register"]
    #[inline(always)]
    pub const fn time_update(&self) -> &TimeUpdate {
        &self.time_update
    }
    #[doc = "0x10 - rtc configure register"]
    #[inline(always)]
    pub const fn time_low0(&self) -> &TimeLow0 {
        &self.time_low0
    }
    #[doc = "0x14 - rtc configure register"]
    #[inline(always)]
    pub const fn time_high0(&self) -> &TimeHigh0 {
        &self.time_high0
    }
    #[doc = "0x18 - rtc configure register"]
    #[inline(always)]
    pub const fn state0(&self) -> &State0 {
        &self.state0
    }
    #[doc = "0x1c - rtc configure register"]
    #[inline(always)]
    pub const fn timer1(&self) -> &Timer1 {
        &self.timer1
    }
    #[doc = "0x20 - rtc configure register"]
    #[inline(always)]
    pub const fn timer2(&self) -> &Timer2 {
        &self.timer2
    }
    #[doc = "0x24 - rtc configure register"]
    #[inline(always)]
    pub const fn timer3(&self) -> &Timer3 {
        &self.timer3
    }
    #[doc = "0x28 - rtc configure register"]
    #[inline(always)]
    pub const fn timer4(&self) -> &Timer4 {
        &self.timer4
    }
    #[doc = "0x2c - rtc configure register"]
    #[inline(always)]
    pub const fn timer5(&self) -> &Timer5 {
        &self.timer5
    }
    #[doc = "0x30 - rtc configure register"]
    #[inline(always)]
    pub const fn timer6(&self) -> &Timer6 {
        &self.timer6
    }
    #[doc = "0x34 - rtc configure register"]
    #[inline(always)]
    pub const fn ana_conf(&self) -> &AnaConf {
        &self.ana_conf
    }
    #[doc = "0x38 - rtc configure register"]
    #[inline(always)]
    pub const fn reset_state(&self) -> &ResetState {
        &self.reset_state
    }
    #[doc = "0x3c - rtc configure register"]
    #[inline(always)]
    pub const fn wakeup_state(&self) -> &WakeupState {
        &self.wakeup_state
    }
    #[doc = "0x40 - rtc configure register"]
    #[inline(always)]
    pub const fn int_ena_rtc(&self) -> &IntEnaRtc {
        &self.int_ena_rtc
    }
    #[doc = "0x44 - rtc configure register"]
    #[inline(always)]
    pub const fn int_raw_rtc(&self) -> &IntRawRtc {
        &self.int_raw_rtc
    }
    #[doc = "0x48 - rtc configure register"]
    #[inline(always)]
    pub const fn int_st_rtc(&self) -> &IntStRtc {
        &self.int_st_rtc
    }
    #[doc = "0x4c - rtc configure register"]
    #[inline(always)]
    pub const fn int_clr_rtc(&self) -> &IntClrRtc {
        &self.int_clr_rtc
    }
    #[doc = "0x50 - rtc configure register"]
    #[inline(always)]
    pub const fn store0(&self) -> &Store0 {
        &self.store0
    }
    #[doc = "0x54 - rtc configure register"]
    #[inline(always)]
    pub const fn store1(&self) -> &Store1 {
        &self.store1
    }
    #[doc = "0x58 - rtc configure register"]
    #[inline(always)]
    pub const fn store2(&self) -> &Store2 {
        &self.store2
    }
    #[doc = "0x5c - rtc configure register"]
    #[inline(always)]
    pub const fn store3(&self) -> &Store3 {
        &self.store3
    }
    #[doc = "0x60 - rtc configure register"]
    #[inline(always)]
    pub const fn ext_xtl_conf(&self) -> &ExtXtlConf {
        &self.ext_xtl_conf
    }
    #[doc = "0x64 - rtc configure register"]
    #[inline(always)]
    pub const fn ext_wakeup_conf(&self) -> &ExtWakeupConf {
        &self.ext_wakeup_conf
    }
    #[doc = "0x68 - rtc configure register"]
    #[inline(always)]
    pub const fn slp_reject_conf(&self) -> &SlpRejectConf {
        &self.slp_reject_conf
    }
    #[doc = "0x6c - rtc configure register"]
    #[inline(always)]
    pub const fn cpu_period_conf(&self) -> &CpuPeriodConf {
        &self.cpu_period_conf
    }
    #[doc = "0x70 - rtc configure register"]
    #[inline(always)]
    pub const fn clk_conf(&self) -> &ClkConf {
        &self.clk_conf
    }
    #[doc = "0x74 - rtc configure register"]
    #[inline(always)]
    pub const fn slow_clk_conf(&self) -> &SlowClkConf {
        &self.slow_clk_conf
    }
    #[doc = "0x78 - rtc configure register"]
    #[inline(always)]
    pub const fn sdio_conf(&self) -> &SdioConf {
        &self.sdio_conf
    }
    #[doc = "0x7c - rtc configure register"]
    #[inline(always)]
    pub const fn bias_conf(&self) -> &BiasConf {
        &self.bias_conf
    }
    #[doc = "0x80 - rtc configure register"]
    #[inline(always)]
    pub const fn rtc_cntl(&self) -> &RtcCntl {
        &self.rtc_cntl
    }
    #[doc = "0x84 - rtc configure register"]
    #[inline(always)]
    pub const fn pwc(&self) -> &Pwc {
        &self.pwc
    }
    #[doc = "0x88 - rtc configure register"]
    #[inline(always)]
    pub const fn dig_pwc(&self) -> &DigPwc {
        &self.dig_pwc
    }
    #[doc = "0x8c - rtc configure register"]
    #[inline(always)]
    pub const fn dig_iso(&self) -> &DigIso {
        &self.dig_iso
    }
    #[doc = "0x90 - rtc configure register"]
    #[inline(always)]
    pub const fn wdtconfig0(&self) -> &Wdtconfig0 {
        &self.wdtconfig0
    }
    #[doc = "0x94 - rtc configure register"]
    #[inline(always)]
    pub const fn wdtconfig1(&self) -> &Wdtconfig1 {
        &self.wdtconfig1
    }
    #[doc = "0x98 - rtc configure register"]
    #[inline(always)]
    pub const fn wdtconfig2(&self) -> &Wdtconfig2 {
        &self.wdtconfig2
    }
    #[doc = "0x9c - rtc configure register"]
    #[inline(always)]
    pub const fn wdtconfig3(&self) -> &Wdtconfig3 {
        &self.wdtconfig3
    }
    #[doc = "0xa0 - rtc configure register"]
    #[inline(always)]
    pub const fn wdtconfig4(&self) -> &Wdtconfig4 {
        &self.wdtconfig4
    }
    #[doc = "0xa4 - rtc configure register"]
    #[inline(always)]
    pub const fn wdtfeed(&self) -> &Wdtfeed {
        &self.wdtfeed
    }
    #[doc = "0xa8 - rtc configure register"]
    #[inline(always)]
    pub const fn wdtwprotect(&self) -> &Wdtwprotect {
        &self.wdtwprotect
    }
    #[doc = "0xac - rtc configure register"]
    #[inline(always)]
    pub const fn swd_conf(&self) -> &SwdConf {
        &self.swd_conf
    }
    #[doc = "0xb0 - rtc configure register"]
    #[inline(always)]
    pub const fn swd_wprotect(&self) -> &SwdWprotect {
        &self.swd_wprotect
    }
    #[doc = "0xb4 - rtc configure register"]
    #[inline(always)]
    pub const fn sw_cpu_stall(&self) -> &SwCpuStall {
        &self.sw_cpu_stall
    }
    #[doc = "0xb8 - rtc configure register"]
    #[inline(always)]
    pub const fn store4(&self) -> &Store4 {
        &self.store4
    }
    #[doc = "0xbc - rtc configure register"]
    #[inline(always)]
    pub const fn store5(&self) -> &Store5 {
        &self.store5
    }
    #[doc = "0xc0 - rtc configure register"]
    #[inline(always)]
    pub const fn store6(&self) -> &Store6 {
        &self.store6
    }
    #[doc = "0xc4 - rtc configure register"]
    #[inline(always)]
    pub const fn store7(&self) -> &Store7 {
        &self.store7
    }
    #[doc = "0xc8 - rtc configure register"]
    #[inline(always)]
    pub const fn low_power_st(&self) -> &LowPowerSt {
        &self.low_power_st
    }
    #[doc = "0xcc - rtc configure register"]
    #[inline(always)]
    pub const fn diag0(&self) -> &Diag0 {
        &self.diag0
    }
    #[doc = "0xd0 - rtc configure register"]
    #[inline(always)]
    pub const fn pad_hold(&self) -> &PadHold {
        &self.pad_hold
    }
    #[doc = "0xd4 - rtc configure register"]
    #[inline(always)]
    pub const fn dig_pad_hold(&self) -> &DigPadHold {
        &self.dig_pad_hold
    }
    #[doc = "0xd8 - rtc configure register"]
    #[inline(always)]
    pub const fn brown_out(&self) -> &BrownOut {
        &self.brown_out
    }
    #[doc = "0xdc - rtc configure register"]
    #[inline(always)]
    pub const fn time_low1(&self) -> &TimeLow1 {
        &self.time_low1
    }
    #[doc = "0xe0 - rtc configure register"]
    #[inline(always)]
    pub const fn time_high1(&self) -> &TimeHigh1 {
        &self.time_high1
    }
    #[doc = "0xe4 - rtc configure register"]
    #[inline(always)]
    pub const fn xtal32k_clk_factor(&self) -> &Xtal32kClkFactor {
        &self.xtal32k_clk_factor
    }
    #[doc = "0xe8 - rtc configure register"]
    #[inline(always)]
    pub const fn xtal32k_conf(&self) -> &Xtal32kConf {
        &self.xtal32k_conf
    }
    #[doc = "0xec - rtc configure register"]
    #[inline(always)]
    pub const fn usb_conf(&self) -> &UsbConf {
        &self.usb_conf
    }
    #[doc = "0xf0 - RTC_CNTL_RTC_SLP_REJECT_CAUSE_REG"]
    #[inline(always)]
    pub const fn slp_reject_cause(&self) -> &SlpRejectCause {
        &self.slp_reject_cause
    }
    #[doc = "0xf4 - rtc configure register"]
    #[inline(always)]
    pub const fn option1(&self) -> &Option1 {
        &self.option1
    }
    #[doc = "0xf8 - RTC_CNTL_RTC_SLP_WAKEUP_CAUSE_REG"]
    #[inline(always)]
    pub const fn slp_wakeup_cause(&self) -> &SlpWakeupCause {
        &self.slp_wakeup_cause
    }
    #[doc = "0xfc - rtc configure register"]
    #[inline(always)]
    pub const fn ulp_cp_timer_1(&self) -> &UlpCpTimer1 {
        &self.ulp_cp_timer_1
    }
    #[doc = "0x100 - rtc configure register"]
    #[inline(always)]
    pub const fn int_ena_rtc_w1ts(&self) -> &IntEnaRtcW1ts {
        &self.int_ena_rtc_w1ts
    }
    #[doc = "0x104 - rtc configure register"]
    #[inline(always)]
    pub const fn int_ena_rtc_w1tc(&self) -> &IntEnaRtcW1tc {
        &self.int_ena_rtc_w1tc
    }
    #[doc = "0x108 - rtc configure register"]
    #[inline(always)]
    pub const fn retention_ctrl(&self) -> &RetentionCtrl {
        &self.retention_ctrl
    }
    #[doc = "0x10c - rtc configure register"]
    #[inline(always)]
    pub const fn fib_sel(&self) -> &FibSel {
        &self.fib_sel
    }
    #[doc = "0x110 - rtc configure register"]
    #[inline(always)]
    pub const fn gpio_wakeup(&self) -> &GpioWakeup {
        &self.gpio_wakeup
    }
    #[doc = "0x114 - rtc configure register"]
    #[inline(always)]
    pub const fn dbg_sel(&self) -> &DbgSel {
        &self.dbg_sel
    }
    #[doc = "0x118 - rtc configure register"]
    #[inline(always)]
    pub const fn dbg_map(&self) -> &DbgMap {
        &self.dbg_map
    }
    #[doc = "0x11c - rtc configure register"]
    #[inline(always)]
    pub const fn sensor_ctrl(&self) -> &SensorCtrl {
        &self.sensor_ctrl
    }
    #[doc = "0x120 - rtc configure register"]
    #[inline(always)]
    pub const fn dbg_sar_sel(&self) -> &DbgSarSel {
        &self.dbg_sar_sel
    }
    #[doc = "0x124 - rtc configure register"]
    #[inline(always)]
    pub const fn pg_ctrl(&self) -> &PgCtrl {
        &self.pg_ctrl
    }
    #[doc = "0x1fc - rtc configure register"]
    #[inline(always)]
    pub const fn date(&self) -> &Date {
        &self.date
    }
}
#[doc = "OPTIONS0 (rw) register accessor: rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`options0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`options0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@options0`] module"]
#[doc(alias = "OPTIONS0")]
pub type Options0 = crate::Reg<options0::Options0Spec>;
#[doc = "rtc configure register"]
pub mod options0;
#[doc = "SLP_TIMER0 (rw) register accessor: rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`slp_timer0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`slp_timer0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@slp_timer0`] module"]
#[doc(alias = "SLP_TIMER0")]
pub type SlpTimer0 = crate::Reg<slp_timer0::SlpTimer0Spec>;
#[doc = "rtc configure register"]
pub mod slp_timer0;
#[doc = "SLP_TIMER1 (rw) register accessor: rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`slp_timer1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`slp_timer1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@slp_timer1`] module"]
#[doc(alias = "SLP_TIMER1")]
pub type SlpTimer1 = crate::Reg<slp_timer1::SlpTimer1Spec>;
#[doc = "rtc configure register"]
pub mod slp_timer1;
#[doc = "TIME_UPDATE (rw) register accessor: rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`time_update::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`time_update::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@time_update`] module"]
#[doc(alias = "TIME_UPDATE")]
pub type TimeUpdate = crate::Reg<time_update::TimeUpdateSpec>;
#[doc = "rtc configure register"]
pub mod time_update;
#[doc = "TIME_LOW0 (r) register accessor: rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`time_low0::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@time_low0`] module"]
#[doc(alias = "TIME_LOW0")]
pub type TimeLow0 = crate::Reg<time_low0::TimeLow0Spec>;
#[doc = "rtc configure register"]
pub mod time_low0;
#[doc = "TIME_HIGH0 (r) register accessor: rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`time_high0::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@time_high0`] module"]
#[doc(alias = "TIME_HIGH0")]
pub type TimeHigh0 = crate::Reg<time_high0::TimeHigh0Spec>;
#[doc = "rtc configure register"]
pub mod time_high0;
#[doc = "STATE0 (rw) register accessor: rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`state0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`state0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@state0`] module"]
#[doc(alias = "STATE0")]
pub type State0 = crate::Reg<state0::State0Spec>;
#[doc = "rtc configure register"]
pub mod state0;
#[doc = "TIMER1 (rw) register accessor: rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`timer1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timer1`] module"]
#[doc(alias = "TIMER1")]
pub type Timer1 = crate::Reg<timer1::Timer1Spec>;
#[doc = "rtc configure register"]
pub mod timer1;
#[doc = "TIMER2 (rw) register accessor: rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`timer2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timer2`] module"]
#[doc(alias = "TIMER2")]
pub type Timer2 = crate::Reg<timer2::Timer2Spec>;
#[doc = "rtc configure register"]
pub mod timer2;
#[doc = "TIMER3 (rw) register accessor: rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`timer3::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer3::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timer3`] module"]
#[doc(alias = "TIMER3")]
pub type Timer3 = crate::Reg<timer3::Timer3Spec>;
#[doc = "rtc configure register"]
pub mod timer3;
#[doc = "TIMER4 (rw) register accessor: rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`timer4::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer4::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timer4`] module"]
#[doc(alias = "TIMER4")]
pub type Timer4 = crate::Reg<timer4::Timer4Spec>;
#[doc = "rtc configure register"]
pub mod timer4;
#[doc = "TIMER5 (rw) register accessor: rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`timer5::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer5::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timer5`] module"]
#[doc(alias = "TIMER5")]
pub type Timer5 = crate::Reg<timer5::Timer5Spec>;
#[doc = "rtc configure register"]
pub mod timer5;
#[doc = "TIMER6 (rw) register accessor: rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`timer6::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer6::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timer6`] module"]
#[doc(alias = "TIMER6")]
pub type Timer6 = crate::Reg<timer6::Timer6Spec>;
#[doc = "rtc configure register"]
pub mod timer6;
#[doc = "ANA_CONF (rw) register accessor: rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`ana_conf::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ana_conf::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ana_conf`] module"]
#[doc(alias = "ANA_CONF")]
pub type AnaConf = crate::Reg<ana_conf::AnaConfSpec>;
#[doc = "rtc configure register"]
pub mod ana_conf;
#[doc = "RESET_STATE (rw) register accessor: rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`reset_state::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`reset_state::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@reset_state`] module"]
#[doc(alias = "RESET_STATE")]
pub type ResetState = crate::Reg<reset_state::ResetStateSpec>;
#[doc = "rtc configure register"]
pub mod reset_state;
#[doc = "WAKEUP_STATE (rw) register accessor: rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`wakeup_state::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wakeup_state::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wakeup_state`] module"]
#[doc(alias = "WAKEUP_STATE")]
pub type WakeupState = crate::Reg<wakeup_state::WakeupStateSpec>;
#[doc = "rtc configure register"]
pub mod wakeup_state;
#[doc = "INT_ENA_RTC (rw) register accessor: rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`int_ena_rtc::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`int_ena_rtc::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@int_ena_rtc`] module"]
#[doc(alias = "INT_ENA_RTC")]
pub type IntEnaRtc = crate::Reg<int_ena_rtc::IntEnaRtcSpec>;
#[doc = "rtc configure register"]
pub mod int_ena_rtc;
#[doc = "INT_RAW_RTC (r) register accessor: rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`int_raw_rtc::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@int_raw_rtc`] module"]
#[doc(alias = "INT_RAW_RTC")]
pub type IntRawRtc = crate::Reg<int_raw_rtc::IntRawRtcSpec>;
#[doc = "rtc configure register"]
pub mod int_raw_rtc;
#[doc = "INT_ST_RTC (r) register accessor: rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`int_st_rtc::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@int_st_rtc`] module"]
#[doc(alias = "INT_ST_RTC")]
pub type IntStRtc = crate::Reg<int_st_rtc::IntStRtcSpec>;
#[doc = "rtc configure register"]
pub mod int_st_rtc;
#[doc = "INT_CLR_RTC (w) register accessor: rtc configure register\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`int_clr_rtc::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@int_clr_rtc`] module"]
#[doc(alias = "INT_CLR_RTC")]
pub type IntClrRtc = crate::Reg<int_clr_rtc::IntClrRtcSpec>;
#[doc = "rtc configure register"]
pub mod int_clr_rtc;
#[doc = "STORE0 (rw) register accessor: rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`store0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`store0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@store0`] module"]
#[doc(alias = "STORE0")]
pub type Store0 = crate::Reg<store0::Store0Spec>;
#[doc = "rtc configure register"]
pub mod store0;
#[doc = "STORE1 (rw) register accessor: rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`store1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`store1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@store1`] module"]
#[doc(alias = "STORE1")]
pub type Store1 = crate::Reg<store1::Store1Spec>;
#[doc = "rtc configure register"]
pub mod store1;
#[doc = "STORE2 (rw) register accessor: rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`store2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`store2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@store2`] module"]
#[doc(alias = "STORE2")]
pub type Store2 = crate::Reg<store2::Store2Spec>;
#[doc = "rtc configure register"]
pub mod store2;
#[doc = "STORE3 (rw) register accessor: rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`store3::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`store3::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@store3`] module"]
#[doc(alias = "STORE3")]
pub type Store3 = crate::Reg<store3::Store3Spec>;
#[doc = "rtc configure register"]
pub mod store3;
#[doc = "EXT_XTL_CONF (rw) register accessor: rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`ext_xtl_conf::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ext_xtl_conf::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ext_xtl_conf`] module"]
#[doc(alias = "EXT_XTL_CONF")]
pub type ExtXtlConf = crate::Reg<ext_xtl_conf::ExtXtlConfSpec>;
#[doc = "rtc configure register"]
pub mod ext_xtl_conf;
#[doc = "EXT_WAKEUP_CONF (rw) register accessor: rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`ext_wakeup_conf::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ext_wakeup_conf::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ext_wakeup_conf`] module"]
#[doc(alias = "EXT_WAKEUP_CONF")]
pub type ExtWakeupConf = crate::Reg<ext_wakeup_conf::ExtWakeupConfSpec>;
#[doc = "rtc configure register"]
pub mod ext_wakeup_conf;
#[doc = "SLP_REJECT_CONF (rw) register accessor: rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`slp_reject_conf::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`slp_reject_conf::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@slp_reject_conf`] module"]
#[doc(alias = "SLP_REJECT_CONF")]
pub type SlpRejectConf = crate::Reg<slp_reject_conf::SlpRejectConfSpec>;
#[doc = "rtc configure register"]
pub mod slp_reject_conf;
#[doc = "CPU_PERIOD_CONF (rw) register accessor: rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_period_conf::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_period_conf::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cpu_period_conf`] module"]
#[doc(alias = "CPU_PERIOD_CONF")]
pub type CpuPeriodConf = crate::Reg<cpu_period_conf::CpuPeriodConfSpec>;
#[doc = "rtc configure register"]
pub mod cpu_period_conf;
#[doc = "CLK_CONF (rw) register accessor: rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`clk_conf::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`clk_conf::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@clk_conf`] module"]
#[doc(alias = "CLK_CONF")]
pub type ClkConf = crate::Reg<clk_conf::ClkConfSpec>;
#[doc = "rtc configure register"]
pub mod clk_conf;
#[doc = "SLOW_CLK_CONF (rw) register accessor: rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`slow_clk_conf::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`slow_clk_conf::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@slow_clk_conf`] module"]
#[doc(alias = "SLOW_CLK_CONF")]
pub type SlowClkConf = crate::Reg<slow_clk_conf::SlowClkConfSpec>;
#[doc = "rtc configure register"]
pub mod slow_clk_conf;
#[doc = "SDIO_CONF (rw) register accessor: rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`sdio_conf::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`sdio_conf::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@sdio_conf`] module"]
#[doc(alias = "SDIO_CONF")]
pub type SdioConf = crate::Reg<sdio_conf::SdioConfSpec>;
#[doc = "rtc configure register"]
pub mod sdio_conf;
#[doc = "BIAS_CONF (rw) register accessor: rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`bias_conf::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bias_conf::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@bias_conf`] module"]
#[doc(alias = "BIAS_CONF")]
pub type BiasConf = crate::Reg<bias_conf::BiasConfSpec>;
#[doc = "rtc configure register"]
pub mod bias_conf;
#[doc = "RTC_CNTL (rw) register accessor: rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`rtc_cntl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rtc_cntl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rtc_cntl`] module"]
#[doc(alias = "RTC_CNTL")]
pub type RtcCntl = crate::Reg<rtc_cntl::RtcCntlSpec>;
#[doc = "rtc configure register"]
pub mod rtc_cntl;
#[doc = "PWC (rw) register accessor: rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`pwc::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwc::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pwc`] module"]
#[doc(alias = "PWC")]
pub type Pwc = crate::Reg<pwc::PwcSpec>;
#[doc = "rtc configure register"]
pub mod pwc;
#[doc = "DIG_PWC (rw) register accessor: rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`dig_pwc::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dig_pwc::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dig_pwc`] module"]
#[doc(alias = "DIG_PWC")]
pub type DigPwc = crate::Reg<dig_pwc::DigPwcSpec>;
#[doc = "rtc configure register"]
pub mod dig_pwc;
#[doc = "DIG_ISO (rw) register accessor: rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`dig_iso::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dig_iso::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dig_iso`] module"]
#[doc(alias = "DIG_ISO")]
pub type DigIso = crate::Reg<dig_iso::DigIsoSpec>;
#[doc = "rtc configure register"]
pub mod dig_iso;
#[doc = "WDTCONFIG0 (rw) register accessor: rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`wdtconfig0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wdtconfig0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wdtconfig0`] module"]
#[doc(alias = "WDTCONFIG0")]
pub type Wdtconfig0 = crate::Reg<wdtconfig0::Wdtconfig0Spec>;
#[doc = "rtc configure register"]
pub mod wdtconfig0;
#[doc = "WDTCONFIG1 (rw) register accessor: rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`wdtconfig1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wdtconfig1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wdtconfig1`] module"]
#[doc(alias = "WDTCONFIG1")]
pub type Wdtconfig1 = crate::Reg<wdtconfig1::Wdtconfig1Spec>;
#[doc = "rtc configure register"]
pub mod wdtconfig1;
#[doc = "WDTCONFIG2 (rw) register accessor: rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`wdtconfig2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wdtconfig2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wdtconfig2`] module"]
#[doc(alias = "WDTCONFIG2")]
pub type Wdtconfig2 = crate::Reg<wdtconfig2::Wdtconfig2Spec>;
#[doc = "rtc configure register"]
pub mod wdtconfig2;
#[doc = "WDTCONFIG3 (rw) register accessor: rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`wdtconfig3::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wdtconfig3::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wdtconfig3`] module"]
#[doc(alias = "WDTCONFIG3")]
pub type Wdtconfig3 = crate::Reg<wdtconfig3::Wdtconfig3Spec>;
#[doc = "rtc configure register"]
pub mod wdtconfig3;
#[doc = "WDTCONFIG4 (rw) register accessor: rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`wdtconfig4::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wdtconfig4::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wdtconfig4`] module"]
#[doc(alias = "WDTCONFIG4")]
pub type Wdtconfig4 = crate::Reg<wdtconfig4::Wdtconfig4Spec>;
#[doc = "rtc configure register"]
pub mod wdtconfig4;
#[doc = "WDTFEED (w) register accessor: rtc configure register\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wdtfeed::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wdtfeed`] module"]
#[doc(alias = "WDTFEED")]
pub type Wdtfeed = crate::Reg<wdtfeed::WdtfeedSpec>;
#[doc = "rtc configure register"]
pub mod wdtfeed;
#[doc = "WDTWPROTECT (rw) register accessor: rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`wdtwprotect::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wdtwprotect::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wdtwprotect`] module"]
#[doc(alias = "WDTWPROTECT")]
pub type Wdtwprotect = crate::Reg<wdtwprotect::WdtwprotectSpec>;
#[doc = "rtc configure register"]
pub mod wdtwprotect;
#[doc = "SWD_CONF (rw) register accessor: rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`swd_conf::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`swd_conf::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@swd_conf`] module"]
#[doc(alias = "SWD_CONF")]
pub type SwdConf = crate::Reg<swd_conf::SwdConfSpec>;
#[doc = "rtc configure register"]
pub mod swd_conf;
#[doc = "SWD_WPROTECT (rw) register accessor: rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`swd_wprotect::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`swd_wprotect::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@swd_wprotect`] module"]
#[doc(alias = "SWD_WPROTECT")]
pub type SwdWprotect = crate::Reg<swd_wprotect::SwdWprotectSpec>;
#[doc = "rtc configure register"]
pub mod swd_wprotect;
#[doc = "SW_CPU_STALL (rw) register accessor: rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`sw_cpu_stall::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`sw_cpu_stall::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@sw_cpu_stall`] module"]
#[doc(alias = "SW_CPU_STALL")]
pub type SwCpuStall = crate::Reg<sw_cpu_stall::SwCpuStallSpec>;
#[doc = "rtc configure register"]
pub mod sw_cpu_stall;
#[doc = "STORE4 (rw) register accessor: rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`store4::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`store4::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@store4`] module"]
#[doc(alias = "STORE4")]
pub type Store4 = crate::Reg<store4::Store4Spec>;
#[doc = "rtc configure register"]
pub mod store4;
#[doc = "STORE5 (rw) register accessor: rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`store5::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`store5::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@store5`] module"]
#[doc(alias = "STORE5")]
pub type Store5 = crate::Reg<store5::Store5Spec>;
#[doc = "rtc configure register"]
pub mod store5;
#[doc = "STORE6 (rw) register accessor: rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`store6::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`store6::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@store6`] module"]
#[doc(alias = "STORE6")]
pub type Store6 = crate::Reg<store6::Store6Spec>;
#[doc = "rtc configure register"]
pub mod store6;
#[doc = "STORE7 (rw) register accessor: rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`store7::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`store7::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@store7`] module"]
#[doc(alias = "STORE7")]
pub type Store7 = crate::Reg<store7::Store7Spec>;
#[doc = "rtc configure register"]
pub mod store7;
#[doc = "LOW_POWER_ST (r) register accessor: rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`low_power_st::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@low_power_st`] module"]
#[doc(alias = "LOW_POWER_ST")]
pub type LowPowerSt = crate::Reg<low_power_st::LowPowerStSpec>;
#[doc = "rtc configure register"]
pub mod low_power_st;
#[doc = "DIAG0 (r) register accessor: rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`diag0::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@diag0`] module"]
#[doc(alias = "DIAG0")]
pub type Diag0 = crate::Reg<diag0::Diag0Spec>;
#[doc = "rtc configure register"]
pub mod diag0;
#[doc = "PAD_HOLD (rw) register accessor: rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`pad_hold::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pad_hold::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pad_hold`] module"]
#[doc(alias = "PAD_HOLD")]
pub type PadHold = crate::Reg<pad_hold::PadHoldSpec>;
#[doc = "rtc configure register"]
pub mod pad_hold;
#[doc = "DIG_PAD_HOLD (rw) register accessor: rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`dig_pad_hold::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dig_pad_hold::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dig_pad_hold`] module"]
#[doc(alias = "DIG_PAD_HOLD")]
pub type DigPadHold = crate::Reg<dig_pad_hold::DigPadHoldSpec>;
#[doc = "rtc configure register"]
pub mod dig_pad_hold;
#[doc = "BROWN_OUT (rw) register accessor: rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`brown_out::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`brown_out::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@brown_out`] module"]
#[doc(alias = "BROWN_OUT")]
pub type BrownOut = crate::Reg<brown_out::BrownOutSpec>;
#[doc = "rtc configure register"]
pub mod brown_out;
#[doc = "TIME_LOW1 (r) register accessor: rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`time_low1::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@time_low1`] module"]
#[doc(alias = "TIME_LOW1")]
pub type TimeLow1 = crate::Reg<time_low1::TimeLow1Spec>;
#[doc = "rtc configure register"]
pub mod time_low1;
#[doc = "TIME_HIGH1 (r) register accessor: rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`time_high1::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@time_high1`] module"]
#[doc(alias = "TIME_HIGH1")]
pub type TimeHigh1 = crate::Reg<time_high1::TimeHigh1Spec>;
#[doc = "rtc configure register"]
pub mod time_high1;
#[doc = "XTAL32K_CLK_FACTOR (rw) register accessor: rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`xtal32k_clk_factor::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`xtal32k_clk_factor::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@xtal32k_clk_factor`] module"]
#[doc(alias = "XTAL32K_CLK_FACTOR")]
pub type Xtal32kClkFactor = crate::Reg<xtal32k_clk_factor::Xtal32kClkFactorSpec>;
#[doc = "rtc configure register"]
pub mod xtal32k_clk_factor;
#[doc = "XTAL32K_CONF (rw) register accessor: rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`xtal32k_conf::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`xtal32k_conf::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@xtal32k_conf`] module"]
#[doc(alias = "XTAL32K_CONF")]
pub type Xtal32kConf = crate::Reg<xtal32k_conf::Xtal32kConfSpec>;
#[doc = "rtc configure register"]
pub mod xtal32k_conf;
#[doc = "USB_CONF (rw) register accessor: rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`usb_conf::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`usb_conf::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@usb_conf`] module"]
#[doc(alias = "USB_CONF")]
pub type UsbConf = crate::Reg<usb_conf::UsbConfSpec>;
#[doc = "rtc configure register"]
pub mod usb_conf;
#[doc = "SLP_REJECT_CAUSE (r) register accessor: RTC_CNTL_RTC_SLP_REJECT_CAUSE_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`slp_reject_cause::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@slp_reject_cause`] module"]
#[doc(alias = "SLP_REJECT_CAUSE")]
pub type SlpRejectCause = crate::Reg<slp_reject_cause::SlpRejectCauseSpec>;
#[doc = "RTC_CNTL_RTC_SLP_REJECT_CAUSE_REG"]
pub mod slp_reject_cause;
#[doc = "OPTION1 (rw) register accessor: rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`option1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`option1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@option1`] module"]
#[doc(alias = "OPTION1")]
pub type Option1 = crate::Reg<option1::Option1Spec>;
#[doc = "rtc configure register"]
pub mod option1;
#[doc = "SLP_WAKEUP_CAUSE (r) register accessor: RTC_CNTL_RTC_SLP_WAKEUP_CAUSE_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`slp_wakeup_cause::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@slp_wakeup_cause`] module"]
#[doc(alias = "SLP_WAKEUP_CAUSE")]
pub type SlpWakeupCause = crate::Reg<slp_wakeup_cause::SlpWakeupCauseSpec>;
#[doc = "RTC_CNTL_RTC_SLP_WAKEUP_CAUSE_REG"]
pub mod slp_wakeup_cause;
#[doc = "ULP_CP_TIMER_1 (rw) register accessor: rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`ulp_cp_timer_1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ulp_cp_timer_1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ulp_cp_timer_1`] module"]
#[doc(alias = "ULP_CP_TIMER_1")]
pub type UlpCpTimer1 = crate::Reg<ulp_cp_timer_1::UlpCpTimer1Spec>;
#[doc = "rtc configure register"]
pub mod ulp_cp_timer_1;
#[doc = "INT_ENA_RTC_W1TS (w) register accessor: rtc configure register\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`int_ena_rtc_w1ts::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@int_ena_rtc_w1ts`] module"]
#[doc(alias = "INT_ENA_RTC_W1TS")]
pub type IntEnaRtcW1ts = crate::Reg<int_ena_rtc_w1ts::IntEnaRtcW1tsSpec>;
#[doc = "rtc configure register"]
pub mod int_ena_rtc_w1ts;
#[doc = "INT_ENA_RTC_W1TC (w) register accessor: rtc configure register\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`int_ena_rtc_w1tc::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@int_ena_rtc_w1tc`] module"]
#[doc(alias = "INT_ENA_RTC_W1TC")]
pub type IntEnaRtcW1tc = crate::Reg<int_ena_rtc_w1tc::IntEnaRtcW1tcSpec>;
#[doc = "rtc configure register"]
pub mod int_ena_rtc_w1tc;
#[doc = "RETENTION_CTRL (rw) register accessor: rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`retention_ctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`retention_ctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@retention_ctrl`] module"]
#[doc(alias = "RETENTION_CTRL")]
pub type RetentionCtrl = crate::Reg<retention_ctrl::RetentionCtrlSpec>;
#[doc = "rtc configure register"]
pub mod retention_ctrl;
#[doc = "FIB_SEL (rw) register accessor: rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`fib_sel::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`fib_sel::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@fib_sel`] module"]
#[doc(alias = "FIB_SEL")]
pub type FibSel = crate::Reg<fib_sel::FibSelSpec>;
#[doc = "rtc configure register"]
pub mod fib_sel;
#[doc = "GPIO_WAKEUP (rw) register accessor: rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_wakeup::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_wakeup::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_wakeup`] module"]
#[doc(alias = "GPIO_WAKEUP")]
pub type GpioWakeup = crate::Reg<gpio_wakeup::GpioWakeupSpec>;
#[doc = "rtc configure register"]
pub mod gpio_wakeup;
#[doc = "DBG_SEL (rw) register accessor: rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`dbg_sel::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dbg_sel::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dbg_sel`] module"]
#[doc(alias = "DBG_SEL")]
pub type DbgSel = crate::Reg<dbg_sel::DbgSelSpec>;
#[doc = "rtc configure register"]
pub mod dbg_sel;
#[doc = "DBG_MAP (rw) register accessor: rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`dbg_map::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dbg_map::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dbg_map`] module"]
#[doc(alias = "DBG_MAP")]
pub type DbgMap = crate::Reg<dbg_map::DbgMapSpec>;
#[doc = "rtc configure register"]
pub mod dbg_map;
#[doc = "SENSOR_CTRL (rw) register accessor: rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`sensor_ctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`sensor_ctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@sensor_ctrl`] module"]
#[doc(alias = "SENSOR_CTRL")]
pub type SensorCtrl = crate::Reg<sensor_ctrl::SensorCtrlSpec>;
#[doc = "rtc configure register"]
pub mod sensor_ctrl;
#[doc = "DBG_SAR_SEL (rw) register accessor: rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`dbg_sar_sel::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dbg_sar_sel::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dbg_sar_sel`] module"]
#[doc(alias = "DBG_SAR_SEL")]
pub type DbgSarSel = crate::Reg<dbg_sar_sel::DbgSarSelSpec>;
#[doc = "rtc configure register"]
pub mod dbg_sar_sel;
#[doc = "PG_CTRL (rw) register accessor: rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`pg_ctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pg_ctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pg_ctrl`] module"]
#[doc(alias = "PG_CTRL")]
pub type PgCtrl = crate::Reg<pg_ctrl::PgCtrlSpec>;
#[doc = "rtc configure register"]
pub mod pg_ctrl;
#[doc = "DATE (rw) register accessor: rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`date::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`date::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@date`] module"]
#[doc(alias = "DATE")]
pub type Date = crate::Reg<date::DateSpec>;
#[doc = "rtc configure register"]
pub mod date;
