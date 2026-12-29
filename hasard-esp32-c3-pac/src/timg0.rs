#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    t0config: T0config,
    t0lo: T0lo,
    t0hi: T0hi,
    t0update: T0update,
    t0alarmlo: T0alarmlo,
    t0alarmhi: T0alarmhi,
    t0loadlo: T0loadlo,
    t0loadhi: T0loadhi,
    t0load: T0load,
    _reserved9: [u8; 0x24],
    wdtconfig0: Wdtconfig0,
    wdtconfig1: Wdtconfig1,
    wdtconfig2: Wdtconfig2,
    wdtconfig3: Wdtconfig3,
    wdtconfig4: Wdtconfig4,
    wdtconfig5: Wdtconfig5,
    wdtfeed: Wdtfeed,
    wdtwprotect: Wdtwprotect,
    rtccalicfg: Rtccalicfg,
    rtccalicfg1: Rtccalicfg1,
    int_ena_timers: IntEnaTimers,
    int_raw_timers: IntRawTimers,
    int_st_timers: IntStTimers,
    int_clr_timers: IntClrTimers,
    rtccalicfg2: Rtccalicfg2,
    _reserved24: [u8; 0x74],
    ntimg_date: NtimgDate,
    regclk: Regclk,
}
impl RegisterBlock {
    #[doc = "0x00 - TIMG_T0CONFIG_REG."]
    #[inline(always)]
    pub const fn t0config(&self) -> &T0config {
        &self.t0config
    }
    #[doc = "0x04 - TIMG_T0LO_REG."]
    #[inline(always)]
    pub const fn t0lo(&self) -> &T0lo {
        &self.t0lo
    }
    #[doc = "0x08 - TIMG_T0HI_REG."]
    #[inline(always)]
    pub const fn t0hi(&self) -> &T0hi {
        &self.t0hi
    }
    #[doc = "0x0c - TIMG_T0UPDATE_REG."]
    #[inline(always)]
    pub const fn t0update(&self) -> &T0update {
        &self.t0update
    }
    #[doc = "0x10 - TIMG_T0ALARMLO_REG."]
    #[inline(always)]
    pub const fn t0alarmlo(&self) -> &T0alarmlo {
        &self.t0alarmlo
    }
    #[doc = "0x14 - TIMG_T0ALARMHI_REG."]
    #[inline(always)]
    pub const fn t0alarmhi(&self) -> &T0alarmhi {
        &self.t0alarmhi
    }
    #[doc = "0x18 - TIMG_T0LOADLO_REG."]
    #[inline(always)]
    pub const fn t0loadlo(&self) -> &T0loadlo {
        &self.t0loadlo
    }
    #[doc = "0x1c - TIMG_T0LOADHI_REG."]
    #[inline(always)]
    pub const fn t0loadhi(&self) -> &T0loadhi {
        &self.t0loadhi
    }
    #[doc = "0x20 - TIMG_T0LOAD_REG."]
    #[inline(always)]
    pub const fn t0load(&self) -> &T0load {
        &self.t0load
    }
    #[doc = "0x48 - TIMG_WDTCONFIG0_REG."]
    #[inline(always)]
    pub const fn wdtconfig0(&self) -> &Wdtconfig0 {
        &self.wdtconfig0
    }
    #[doc = "0x4c - TIMG_WDTCONFIG1_REG."]
    #[inline(always)]
    pub const fn wdtconfig1(&self) -> &Wdtconfig1 {
        &self.wdtconfig1
    }
    #[doc = "0x50 - TIMG_WDTCONFIG2_REG."]
    #[inline(always)]
    pub const fn wdtconfig2(&self) -> &Wdtconfig2 {
        &self.wdtconfig2
    }
    #[doc = "0x54 - TIMG_WDTCONFIG3_REG."]
    #[inline(always)]
    pub const fn wdtconfig3(&self) -> &Wdtconfig3 {
        &self.wdtconfig3
    }
    #[doc = "0x58 - TIMG_WDTCONFIG4_REG."]
    #[inline(always)]
    pub const fn wdtconfig4(&self) -> &Wdtconfig4 {
        &self.wdtconfig4
    }
    #[doc = "0x5c - TIMG_WDTCONFIG5_REG."]
    #[inline(always)]
    pub const fn wdtconfig5(&self) -> &Wdtconfig5 {
        &self.wdtconfig5
    }
    #[doc = "0x60 - TIMG_WDTFEED_REG."]
    #[inline(always)]
    pub const fn wdtfeed(&self) -> &Wdtfeed {
        &self.wdtfeed
    }
    #[doc = "0x64 - TIMG_WDTWPROTECT_REG."]
    #[inline(always)]
    pub const fn wdtwprotect(&self) -> &Wdtwprotect {
        &self.wdtwprotect
    }
    #[doc = "0x68 - TIMG_RTCCALICFG_REG."]
    #[inline(always)]
    pub const fn rtccalicfg(&self) -> &Rtccalicfg {
        &self.rtccalicfg
    }
    #[doc = "0x6c - TIMG_RTCCALICFG1_REG."]
    #[inline(always)]
    pub const fn rtccalicfg1(&self) -> &Rtccalicfg1 {
        &self.rtccalicfg1
    }
    #[doc = "0x70 - INT_ENA_TIMG_REG"]
    #[inline(always)]
    pub const fn int_ena_timers(&self) -> &IntEnaTimers {
        &self.int_ena_timers
    }
    #[doc = "0x74 - INT_RAW_TIMG_REG"]
    #[inline(always)]
    pub const fn int_raw_timers(&self) -> &IntRawTimers {
        &self.int_raw_timers
    }
    #[doc = "0x78 - INT_ST_TIMG_REG"]
    #[inline(always)]
    pub const fn int_st_timers(&self) -> &IntStTimers {
        &self.int_st_timers
    }
    #[doc = "0x7c - INT_CLR_TIMG_REG"]
    #[inline(always)]
    pub const fn int_clr_timers(&self) -> &IntClrTimers {
        &self.int_clr_timers
    }
    #[doc = "0x80 - TIMG_RTCCALICFG2_REG."]
    #[inline(always)]
    pub const fn rtccalicfg2(&self) -> &Rtccalicfg2 {
        &self.rtccalicfg2
    }
    #[doc = "0xf8 - TIMG_NTIMG_DATE_REG."]
    #[inline(always)]
    pub const fn ntimg_date(&self) -> &NtimgDate {
        &self.ntimg_date
    }
    #[doc = "0xfc - TIMG_REGCLK_REG."]
    #[inline(always)]
    pub const fn regclk(&self) -> &Regclk {
        &self.regclk
    }
}
#[doc = "T0CONFIG (rw) register accessor: TIMG_T0CONFIG_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`t0config::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`t0config::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@t0config`] module"]
#[doc(alias = "T0CONFIG")]
pub type T0config = crate::Reg<t0config::T0configSpec>;
#[doc = "TIMG_T0CONFIG_REG."]
pub mod t0config;
#[doc = "T0LO (r) register accessor: TIMG_T0LO_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`t0lo::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@t0lo`] module"]
#[doc(alias = "T0LO")]
pub type T0lo = crate::Reg<t0lo::T0loSpec>;
#[doc = "TIMG_T0LO_REG."]
pub mod t0lo;
#[doc = "T0HI (r) register accessor: TIMG_T0HI_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`t0hi::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@t0hi`] module"]
#[doc(alias = "T0HI")]
pub type T0hi = crate::Reg<t0hi::T0hiSpec>;
#[doc = "TIMG_T0HI_REG."]
pub mod t0hi;
#[doc = "T0UPDATE (rw) register accessor: TIMG_T0UPDATE_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`t0update::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`t0update::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@t0update`] module"]
#[doc(alias = "T0UPDATE")]
pub type T0update = crate::Reg<t0update::T0updateSpec>;
#[doc = "TIMG_T0UPDATE_REG."]
pub mod t0update;
#[doc = "T0ALARMLO (rw) register accessor: TIMG_T0ALARMLO_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`t0alarmlo::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`t0alarmlo::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@t0alarmlo`] module"]
#[doc(alias = "T0ALARMLO")]
pub type T0alarmlo = crate::Reg<t0alarmlo::T0alarmloSpec>;
#[doc = "TIMG_T0ALARMLO_REG."]
pub mod t0alarmlo;
#[doc = "T0ALARMHI (rw) register accessor: TIMG_T0ALARMHI_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`t0alarmhi::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`t0alarmhi::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@t0alarmhi`] module"]
#[doc(alias = "T0ALARMHI")]
pub type T0alarmhi = crate::Reg<t0alarmhi::T0alarmhiSpec>;
#[doc = "TIMG_T0ALARMHI_REG."]
pub mod t0alarmhi;
#[doc = "T0LOADLO (rw) register accessor: TIMG_T0LOADLO_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`t0loadlo::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`t0loadlo::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@t0loadlo`] module"]
#[doc(alias = "T0LOADLO")]
pub type T0loadlo = crate::Reg<t0loadlo::T0loadloSpec>;
#[doc = "TIMG_T0LOADLO_REG."]
pub mod t0loadlo;
#[doc = "T0LOADHI (rw) register accessor: TIMG_T0LOADHI_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`t0loadhi::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`t0loadhi::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@t0loadhi`] module"]
#[doc(alias = "T0LOADHI")]
pub type T0loadhi = crate::Reg<t0loadhi::T0loadhiSpec>;
#[doc = "TIMG_T0LOADHI_REG."]
pub mod t0loadhi;
#[doc = "T0LOAD (w) register accessor: TIMG_T0LOAD_REG.\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`t0load::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@t0load`] module"]
#[doc(alias = "T0LOAD")]
pub type T0load = crate::Reg<t0load::T0loadSpec>;
#[doc = "TIMG_T0LOAD_REG."]
pub mod t0load;
#[doc = "WDTCONFIG0 (rw) register accessor: TIMG_WDTCONFIG0_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`wdtconfig0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wdtconfig0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wdtconfig0`] module"]
#[doc(alias = "WDTCONFIG0")]
pub type Wdtconfig0 = crate::Reg<wdtconfig0::Wdtconfig0Spec>;
#[doc = "TIMG_WDTCONFIG0_REG."]
pub mod wdtconfig0;
#[doc = "WDTCONFIG1 (rw) register accessor: TIMG_WDTCONFIG1_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`wdtconfig1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wdtconfig1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wdtconfig1`] module"]
#[doc(alias = "WDTCONFIG1")]
pub type Wdtconfig1 = crate::Reg<wdtconfig1::Wdtconfig1Spec>;
#[doc = "TIMG_WDTCONFIG1_REG."]
pub mod wdtconfig1;
#[doc = "WDTCONFIG2 (rw) register accessor: TIMG_WDTCONFIG2_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`wdtconfig2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wdtconfig2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wdtconfig2`] module"]
#[doc(alias = "WDTCONFIG2")]
pub type Wdtconfig2 = crate::Reg<wdtconfig2::Wdtconfig2Spec>;
#[doc = "TIMG_WDTCONFIG2_REG."]
pub mod wdtconfig2;
#[doc = "WDTCONFIG3 (rw) register accessor: TIMG_WDTCONFIG3_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`wdtconfig3::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wdtconfig3::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wdtconfig3`] module"]
#[doc(alias = "WDTCONFIG3")]
pub type Wdtconfig3 = crate::Reg<wdtconfig3::Wdtconfig3Spec>;
#[doc = "TIMG_WDTCONFIG3_REG."]
pub mod wdtconfig3;
#[doc = "WDTCONFIG4 (rw) register accessor: TIMG_WDTCONFIG4_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`wdtconfig4::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wdtconfig4::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wdtconfig4`] module"]
#[doc(alias = "WDTCONFIG4")]
pub type Wdtconfig4 = crate::Reg<wdtconfig4::Wdtconfig4Spec>;
#[doc = "TIMG_WDTCONFIG4_REG."]
pub mod wdtconfig4;
#[doc = "WDTCONFIG5 (rw) register accessor: TIMG_WDTCONFIG5_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`wdtconfig5::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wdtconfig5::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wdtconfig5`] module"]
#[doc(alias = "WDTCONFIG5")]
pub type Wdtconfig5 = crate::Reg<wdtconfig5::Wdtconfig5Spec>;
#[doc = "TIMG_WDTCONFIG5_REG."]
pub mod wdtconfig5;
#[doc = "WDTFEED (w) register accessor: TIMG_WDTFEED_REG.\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wdtfeed::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wdtfeed`] module"]
#[doc(alias = "WDTFEED")]
pub type Wdtfeed = crate::Reg<wdtfeed::WdtfeedSpec>;
#[doc = "TIMG_WDTFEED_REG."]
pub mod wdtfeed;
#[doc = "WDTWPROTECT (rw) register accessor: TIMG_WDTWPROTECT_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`wdtwprotect::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wdtwprotect::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wdtwprotect`] module"]
#[doc(alias = "WDTWPROTECT")]
pub type Wdtwprotect = crate::Reg<wdtwprotect::WdtwprotectSpec>;
#[doc = "TIMG_WDTWPROTECT_REG."]
pub mod wdtwprotect;
#[doc = "RTCCALICFG (rw) register accessor: TIMG_RTCCALICFG_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`rtccalicfg::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rtccalicfg::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rtccalicfg`] module"]
#[doc(alias = "RTCCALICFG")]
pub type Rtccalicfg = crate::Reg<rtccalicfg::RtccalicfgSpec>;
#[doc = "TIMG_RTCCALICFG_REG."]
pub mod rtccalicfg;
#[doc = "RTCCALICFG1 (r) register accessor: TIMG_RTCCALICFG1_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`rtccalicfg1::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rtccalicfg1`] module"]
#[doc(alias = "RTCCALICFG1")]
pub type Rtccalicfg1 = crate::Reg<rtccalicfg1::Rtccalicfg1Spec>;
#[doc = "TIMG_RTCCALICFG1_REG."]
pub mod rtccalicfg1;
#[doc = "INT_ENA_TIMERS (rw) register accessor: INT_ENA_TIMG_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`int_ena_timers::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`int_ena_timers::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@int_ena_timers`] module"]
#[doc(alias = "INT_ENA_TIMERS")]
pub type IntEnaTimers = crate::Reg<int_ena_timers::IntEnaTimersSpec>;
#[doc = "INT_ENA_TIMG_REG"]
pub mod int_ena_timers;
#[doc = "INT_RAW_TIMERS (r) register accessor: INT_RAW_TIMG_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`int_raw_timers::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@int_raw_timers`] module"]
#[doc(alias = "INT_RAW_TIMERS")]
pub type IntRawTimers = crate::Reg<int_raw_timers::IntRawTimersSpec>;
#[doc = "INT_RAW_TIMG_REG"]
pub mod int_raw_timers;
#[doc = "INT_ST_TIMERS (r) register accessor: INT_ST_TIMG_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`int_st_timers::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@int_st_timers`] module"]
#[doc(alias = "INT_ST_TIMERS")]
pub type IntStTimers = crate::Reg<int_st_timers::IntStTimersSpec>;
#[doc = "INT_ST_TIMG_REG"]
pub mod int_st_timers;
#[doc = "INT_CLR_TIMERS (w) register accessor: INT_CLR_TIMG_REG\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`int_clr_timers::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@int_clr_timers`] module"]
#[doc(alias = "INT_CLR_TIMERS")]
pub type IntClrTimers = crate::Reg<int_clr_timers::IntClrTimersSpec>;
#[doc = "INT_CLR_TIMG_REG"]
pub mod int_clr_timers;
#[doc = "RTCCALICFG2 (rw) register accessor: TIMG_RTCCALICFG2_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`rtccalicfg2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rtccalicfg2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rtccalicfg2`] module"]
#[doc(alias = "RTCCALICFG2")]
pub type Rtccalicfg2 = crate::Reg<rtccalicfg2::Rtccalicfg2Spec>;
#[doc = "TIMG_RTCCALICFG2_REG."]
pub mod rtccalicfg2;
#[doc = "NTIMG_DATE (rw) register accessor: TIMG_NTIMG_DATE_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`ntimg_date::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ntimg_date::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ntimg_date`] module"]
#[doc(alias = "NTIMG_DATE")]
pub type NtimgDate = crate::Reg<ntimg_date::NtimgDateSpec>;
#[doc = "TIMG_NTIMG_DATE_REG."]
pub mod ntimg_date;
#[doc = "REGCLK (rw) register accessor: TIMG_REGCLK_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`regclk::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`regclk::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@regclk`] module"]
#[doc(alias = "REGCLK")]
pub type Regclk = crate::Reg<regclk::RegclkSpec>;
#[doc = "TIMG_REGCLK_REG."]
pub mod regclk;
