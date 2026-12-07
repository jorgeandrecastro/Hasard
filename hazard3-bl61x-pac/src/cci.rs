#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    cci_cfg: CciCfg,
    cci_addr: CciAddr,
    cci_wdata: CciWdata,
    cci_rdata: CciRdata,
    cci_ctl: CciCtl,
    _reserved5: [u8; 0x073c],
    audio_pll_cfg0: AudioPllCfg0,
    audio_pll_cfg1: AudioPllCfg1,
    audio_pll_cfg2: AudioPllCfg2,
    audio_pll_cfg3: AudioPllCfg3,
    audio_pll_cfg4: AudioPllCfg4,
    audio_pll_cfg5: AudioPllCfg5,
    audio_pll_cfg6: AudioPllCfg6,
    audio_pll_cfg7: AudioPllCfg7,
    audio_pll_cfg8: AudioPllCfg8,
    audio_pll_cfg9: AudioPllCfg9,
    audio_pll_cfg10: AudioPllCfg10,
    audio_pll_cfg11: AudioPllCfg11,
}
impl RegisterBlock {
    #[doc = "0x00 - cci_cfg register"]
    #[inline(always)]
    pub const fn cci_cfg(&self) -> &CciCfg {
        &self.cci_cfg
    }
    #[doc = "0x04 - cci_addr register"]
    #[inline(always)]
    pub const fn cci_addr(&self) -> &CciAddr {
        &self.cci_addr
    }
    #[doc = "0x08 - cci_wdata register"]
    #[inline(always)]
    pub const fn cci_wdata(&self) -> &CciWdata {
        &self.cci_wdata
    }
    #[doc = "0x0c - cci_rdata register"]
    #[inline(always)]
    pub const fn cci_rdata(&self) -> &CciRdata {
        &self.cci_rdata
    }
    #[doc = "0x10 - cci_ctl register"]
    #[inline(always)]
    pub const fn cci_ctl(&self) -> &CciCtl {
        &self.cci_ctl
    }
    #[doc = "0x750 - audio_pll_cfg0 register"]
    #[inline(always)]
    pub const fn audio_pll_cfg0(&self) -> &AudioPllCfg0 {
        &self.audio_pll_cfg0
    }
    #[doc = "0x754 - audio_pll_cfg1 register"]
    #[inline(always)]
    pub const fn audio_pll_cfg1(&self) -> &AudioPllCfg1 {
        &self.audio_pll_cfg1
    }
    #[doc = "0x758 - audio_pll_cfg2 register"]
    #[inline(always)]
    pub const fn audio_pll_cfg2(&self) -> &AudioPllCfg2 {
        &self.audio_pll_cfg2
    }
    #[doc = "0x75c - audio_pll_cfg3 register"]
    #[inline(always)]
    pub const fn audio_pll_cfg3(&self) -> &AudioPllCfg3 {
        &self.audio_pll_cfg3
    }
    #[doc = "0x760 - audio_pll_cfg4 register"]
    #[inline(always)]
    pub const fn audio_pll_cfg4(&self) -> &AudioPllCfg4 {
        &self.audio_pll_cfg4
    }
    #[doc = "0x764 - audio_pll_cfg5 register"]
    #[inline(always)]
    pub const fn audio_pll_cfg5(&self) -> &AudioPllCfg5 {
        &self.audio_pll_cfg5
    }
    #[doc = "0x768 - audio_pll_cfg6 register"]
    #[inline(always)]
    pub const fn audio_pll_cfg6(&self) -> &AudioPllCfg6 {
        &self.audio_pll_cfg6
    }
    #[doc = "0x76c - audio_pll_cfg7 register"]
    #[inline(always)]
    pub const fn audio_pll_cfg7(&self) -> &AudioPllCfg7 {
        &self.audio_pll_cfg7
    }
    #[doc = "0x770 - audio_pll_cfg8 register"]
    #[inline(always)]
    pub const fn audio_pll_cfg8(&self) -> &AudioPllCfg8 {
        &self.audio_pll_cfg8
    }
    #[doc = "0x774 - audio_pll_cfg9 register"]
    #[inline(always)]
    pub const fn audio_pll_cfg9(&self) -> &AudioPllCfg9 {
        &self.audio_pll_cfg9
    }
    #[doc = "0x778 - audio_pll_cfg10 register"]
    #[inline(always)]
    pub const fn audio_pll_cfg10(&self) -> &AudioPllCfg10 {
        &self.audio_pll_cfg10
    }
    #[doc = "0x77c - audio_pll_cfg11 register"]
    #[inline(always)]
    pub const fn audio_pll_cfg11(&self) -> &AudioPllCfg11 {
        &self.audio_pll_cfg11
    }
}
#[doc = "cci_cfg (rw) register accessor: cci_cfg register\n\nYou can [`read`](crate::Reg::read) this register and get [`cci_cfg::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cci_cfg::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cci_cfg`] module"]
#[doc(alias = "cci_cfg")]
pub type CciCfg = crate::Reg<cci_cfg::CciCfgSpec>;
#[doc = "cci_cfg register"]
pub mod cci_cfg;
#[doc = "cci_addr (rw) register accessor: cci_addr register\n\nYou can [`read`](crate::Reg::read) this register and get [`cci_addr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cci_addr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cci_addr`] module"]
#[doc(alias = "cci_addr")]
pub type CciAddr = crate::Reg<cci_addr::CciAddrSpec>;
#[doc = "cci_addr register"]
pub mod cci_addr;
#[doc = "cci_wdata (rw) register accessor: cci_wdata register\n\nYou can [`read`](crate::Reg::read) this register and get [`cci_wdata::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cci_wdata::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cci_wdata`] module"]
#[doc(alias = "cci_wdata")]
pub type CciWdata = crate::Reg<cci_wdata::CciWdataSpec>;
#[doc = "cci_wdata register"]
pub mod cci_wdata;
#[doc = "cci_rdata (rw) register accessor: cci_rdata register\n\nYou can [`read`](crate::Reg::read) this register and get [`cci_rdata::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cci_rdata::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cci_rdata`] module"]
#[doc(alias = "cci_rdata")]
pub type CciRdata = crate::Reg<cci_rdata::CciRdataSpec>;
#[doc = "cci_rdata register"]
pub mod cci_rdata;
#[doc = "cci_ctl (rw) register accessor: cci_ctl register\n\nYou can [`read`](crate::Reg::read) this register and get [`cci_ctl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cci_ctl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cci_ctl`] module"]
#[doc(alias = "cci_ctl")]
pub type CciCtl = crate::Reg<cci_ctl::CciCtlSpec>;
#[doc = "cci_ctl register"]
pub mod cci_ctl;
#[doc = "audio_pll_cfg0 (rw) register accessor: audio_pll_cfg0 register\n\nYou can [`read`](crate::Reg::read) this register and get [`audio_pll_cfg0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`audio_pll_cfg0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@audio_pll_cfg0`] module"]
#[doc(alias = "audio_pll_cfg0")]
pub type AudioPllCfg0 = crate::Reg<audio_pll_cfg0::AudioPllCfg0Spec>;
#[doc = "audio_pll_cfg0 register"]
pub mod audio_pll_cfg0;
#[doc = "audio_pll_cfg1 (rw) register accessor: audio_pll_cfg1 register\n\nYou can [`read`](crate::Reg::read) this register and get [`audio_pll_cfg1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`audio_pll_cfg1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@audio_pll_cfg1`] module"]
#[doc(alias = "audio_pll_cfg1")]
pub type AudioPllCfg1 = crate::Reg<audio_pll_cfg1::AudioPllCfg1Spec>;
#[doc = "audio_pll_cfg1 register"]
pub mod audio_pll_cfg1;
#[doc = "audio_pll_cfg2 (rw) register accessor: audio_pll_cfg2 register\n\nYou can [`read`](crate::Reg::read) this register and get [`audio_pll_cfg2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`audio_pll_cfg2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@audio_pll_cfg2`] module"]
#[doc(alias = "audio_pll_cfg2")]
pub type AudioPllCfg2 = crate::Reg<audio_pll_cfg2::AudioPllCfg2Spec>;
#[doc = "audio_pll_cfg2 register"]
pub mod audio_pll_cfg2;
#[doc = "audio_pll_cfg3 (rw) register accessor: audio_pll_cfg3 register\n\nYou can [`read`](crate::Reg::read) this register and get [`audio_pll_cfg3::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`audio_pll_cfg3::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@audio_pll_cfg3`] module"]
#[doc(alias = "audio_pll_cfg3")]
pub type AudioPllCfg3 = crate::Reg<audio_pll_cfg3::AudioPllCfg3Spec>;
#[doc = "audio_pll_cfg3 register"]
pub mod audio_pll_cfg3;
#[doc = "audio_pll_cfg4 (rw) register accessor: audio_pll_cfg4 register\n\nYou can [`read`](crate::Reg::read) this register and get [`audio_pll_cfg4::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`audio_pll_cfg4::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@audio_pll_cfg4`] module"]
#[doc(alias = "audio_pll_cfg4")]
pub type AudioPllCfg4 = crate::Reg<audio_pll_cfg4::AudioPllCfg4Spec>;
#[doc = "audio_pll_cfg4 register"]
pub mod audio_pll_cfg4;
#[doc = "audio_pll_cfg5 (rw) register accessor: audio_pll_cfg5 register\n\nYou can [`read`](crate::Reg::read) this register and get [`audio_pll_cfg5::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`audio_pll_cfg5::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@audio_pll_cfg5`] module"]
#[doc(alias = "audio_pll_cfg5")]
pub type AudioPllCfg5 = crate::Reg<audio_pll_cfg5::AudioPllCfg5Spec>;
#[doc = "audio_pll_cfg5 register"]
pub mod audio_pll_cfg5;
#[doc = "audio_pll_cfg6 (rw) register accessor: audio_pll_cfg6 register\n\nYou can [`read`](crate::Reg::read) this register and get [`audio_pll_cfg6::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`audio_pll_cfg6::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@audio_pll_cfg6`] module"]
#[doc(alias = "audio_pll_cfg6")]
pub type AudioPllCfg6 = crate::Reg<audio_pll_cfg6::AudioPllCfg6Spec>;
#[doc = "audio_pll_cfg6 register"]
pub mod audio_pll_cfg6;
#[doc = "audio_pll_cfg7 (rw) register accessor: audio_pll_cfg7 register\n\nYou can [`read`](crate::Reg::read) this register and get [`audio_pll_cfg7::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`audio_pll_cfg7::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@audio_pll_cfg7`] module"]
#[doc(alias = "audio_pll_cfg7")]
pub type AudioPllCfg7 = crate::Reg<audio_pll_cfg7::AudioPllCfg7Spec>;
#[doc = "audio_pll_cfg7 register"]
pub mod audio_pll_cfg7;
#[doc = "audio_pll_cfg8 (rw) register accessor: audio_pll_cfg8 register\n\nYou can [`read`](crate::Reg::read) this register and get [`audio_pll_cfg8::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`audio_pll_cfg8::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@audio_pll_cfg8`] module"]
#[doc(alias = "audio_pll_cfg8")]
pub type AudioPllCfg8 = crate::Reg<audio_pll_cfg8::AudioPllCfg8Spec>;
#[doc = "audio_pll_cfg8 register"]
pub mod audio_pll_cfg8;
#[doc = "audio_pll_cfg9 (rw) register accessor: audio_pll_cfg9 register\n\nYou can [`read`](crate::Reg::read) this register and get [`audio_pll_cfg9::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`audio_pll_cfg9::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@audio_pll_cfg9`] module"]
#[doc(alias = "audio_pll_cfg9")]
pub type AudioPllCfg9 = crate::Reg<audio_pll_cfg9::AudioPllCfg9Spec>;
#[doc = "audio_pll_cfg9 register"]
pub mod audio_pll_cfg9;
#[doc = "audio_pll_cfg10 (rw) register accessor: audio_pll_cfg10 register\n\nYou can [`read`](crate::Reg::read) this register and get [`audio_pll_cfg10::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`audio_pll_cfg10::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@audio_pll_cfg10`] module"]
#[doc(alias = "audio_pll_cfg10")]
pub type AudioPllCfg10 = crate::Reg<audio_pll_cfg10::AudioPllCfg10Spec>;
#[doc = "audio_pll_cfg10 register"]
pub mod audio_pll_cfg10;
#[doc = "audio_pll_cfg11 (rw) register accessor: audio_pll_cfg11 register\n\nYou can [`read`](crate::Reg::read) this register and get [`audio_pll_cfg11::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`audio_pll_cfg11::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@audio_pll_cfg11`] module"]
#[doc(alias = "audio_pll_cfg11")]
pub type AudioPllCfg11 = crate::Reg<audio_pll_cfg11::AudioPllCfg11Spec>;
#[doc = "audio_pll_cfg11 register"]
pub mod audio_pll_cfg11;
