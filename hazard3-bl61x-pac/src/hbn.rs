#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    hbn_ctl: HbnCtl,
    hbn_time_l: HbnTimeL,
    hbn_time_h: HbnTimeH,
    rtc_time_l: RtcTimeL,
    rtc_time_h: RtcTimeH,
    hbn_irq_mode: HbnIrqMode,
    hbn_irq_stat: HbnIrqStat,
    hbn_irq_clr: HbnIrqClr,
    hbn_pir_cfg: HbnPirCfg,
    hbn_pir_vth: HbnPirVth,
    hbn_pir_interval: HbnPirInterval,
    hbn_bor_cfg: HbnBorCfg,
    hbn_glb: HbnGlb,
    hbn_sram: HbnSram,
    hbn_pad_ctrl_0: HbnPadCtrl0,
    hbn_pad_ctrl_1: HbnPadCtrl1,
    vbat_ldo: VbatLdo,
    _reserved17: [u8; 0xbc],
    hbn_rsv0: HbnRsv0,
    hbn_rsv1: HbnRsv1,
    hbn_rsv2: HbnRsv2,
    hbn_rsv3: HbnRsv3,
    _reserved21: [u8; 0xf0],
    rc32k_ctrl0: Rc32kCtrl0,
    xtal32k: Xtal32k,
    rtc_control_0: RtcControl0,
    rtc_control_1: RtcControl1,
}
impl RegisterBlock {
    #[doc = "0x00 - HBN_CTL register"]
    #[inline(always)]
    pub const fn hbn_ctl(&self) -> &HbnCtl {
        &self.hbn_ctl
    }
    #[doc = "0x04 - HBN_TIME_L register"]
    #[inline(always)]
    pub const fn hbn_time_l(&self) -> &HbnTimeL {
        &self.hbn_time_l
    }
    #[doc = "0x08 - HBN_TIME_H register"]
    #[inline(always)]
    pub const fn hbn_time_h(&self) -> &HbnTimeH {
        &self.hbn_time_h
    }
    #[doc = "0x0c - RTC_TIME_L register"]
    #[inline(always)]
    pub const fn rtc_time_l(&self) -> &RtcTimeL {
        &self.rtc_time_l
    }
    #[doc = "0x10 - RTC_TIME_H register"]
    #[inline(always)]
    pub const fn rtc_time_h(&self) -> &RtcTimeH {
        &self.rtc_time_h
    }
    #[doc = "0x14 - HBN_IRQ_MODE register"]
    #[inline(always)]
    pub const fn hbn_irq_mode(&self) -> &HbnIrqMode {
        &self.hbn_irq_mode
    }
    #[doc = "0x18 - HBN_IRQ_STAT register"]
    #[inline(always)]
    pub const fn hbn_irq_stat(&self) -> &HbnIrqStat {
        &self.hbn_irq_stat
    }
    #[doc = "0x1c - HBN_IRQ_CLR register"]
    #[inline(always)]
    pub const fn hbn_irq_clr(&self) -> &HbnIrqClr {
        &self.hbn_irq_clr
    }
    #[doc = "0x20 - HBN_PIR_CFG register"]
    #[inline(always)]
    pub const fn hbn_pir_cfg(&self) -> &HbnPirCfg {
        &self.hbn_pir_cfg
    }
    #[doc = "0x24 - HBN_PIR_VTH register"]
    #[inline(always)]
    pub const fn hbn_pir_vth(&self) -> &HbnPirVth {
        &self.hbn_pir_vth
    }
    #[doc = "0x28 - HBN_PIR_INTERVAL register"]
    #[inline(always)]
    pub const fn hbn_pir_interval(&self) -> &HbnPirInterval {
        &self.hbn_pir_interval
    }
    #[doc = "0x2c - HBN_BOR_CFG register"]
    #[inline(always)]
    pub const fn hbn_bor_cfg(&self) -> &HbnBorCfg {
        &self.hbn_bor_cfg
    }
    #[doc = "0x30 - HBN_GLB register"]
    #[inline(always)]
    pub const fn hbn_glb(&self) -> &HbnGlb {
        &self.hbn_glb
    }
    #[doc = "0x34 - HBN_SRAM register"]
    #[inline(always)]
    pub const fn hbn_sram(&self) -> &HbnSram {
        &self.hbn_sram
    }
    #[doc = "0x38 - HBN_PAD_CTRL_0 register"]
    #[inline(always)]
    pub const fn hbn_pad_ctrl_0(&self) -> &HbnPadCtrl0 {
        &self.hbn_pad_ctrl_0
    }
    #[doc = "0x3c - HBN_PAD_CTRL_1 register"]
    #[inline(always)]
    pub const fn hbn_pad_ctrl_1(&self) -> &HbnPadCtrl1 {
        &self.hbn_pad_ctrl_1
    }
    #[doc = "0x40 - vbat_ldo register"]
    #[inline(always)]
    pub const fn vbat_ldo(&self) -> &VbatLdo {
        &self.vbat_ldo
    }
    #[doc = "0x100 - HBN_RSV0 register"]
    #[inline(always)]
    pub const fn hbn_rsv0(&self) -> &HbnRsv0 {
        &self.hbn_rsv0
    }
    #[doc = "0x104 - HBN_RSV1 register"]
    #[inline(always)]
    pub const fn hbn_rsv1(&self) -> &HbnRsv1 {
        &self.hbn_rsv1
    }
    #[doc = "0x108 - HBN_RSV2 register"]
    #[inline(always)]
    pub const fn hbn_rsv2(&self) -> &HbnRsv2 {
        &self.hbn_rsv2
    }
    #[doc = "0x10c - HBN_RSV3 register"]
    #[inline(always)]
    pub const fn hbn_rsv3(&self) -> &HbnRsv3 {
        &self.hbn_rsv3
    }
    #[doc = "0x200 - rc32k_ctrl0 register"]
    #[inline(always)]
    pub const fn rc32k_ctrl0(&self) -> &Rc32kCtrl0 {
        &self.rc32k_ctrl0
    }
    #[doc = "0x204 - xtal32k register"]
    #[inline(always)]
    pub const fn xtal32k(&self) -> &Xtal32k {
        &self.xtal32k
    }
    #[doc = "0x208 - Real-Time Clock control and reset register 0"]
    #[inline(always)]
    pub const fn rtc_control_0(&self) -> &RtcControl0 {
        &self.rtc_control_0
    }
    #[doc = "0x20c - Real-Time Clock control and reset register 1"]
    #[inline(always)]
    pub const fn rtc_control_1(&self) -> &RtcControl1 {
        &self.rtc_control_1
    }
}
#[doc = "hbn_ctl (rw) register accessor: HBN_CTL register\n\nYou can [`read`](crate::Reg::read) this register and get [`hbn_ctl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`hbn_ctl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@hbn_ctl`] module"]
#[doc(alias = "hbn_ctl")]
pub type HbnCtl = crate::Reg<hbn_ctl::HbnCtlSpec>;
#[doc = "HBN_CTL register"]
pub mod hbn_ctl;
#[doc = "hbn_time_l (rw) register accessor: HBN_TIME_L register\n\nYou can [`read`](crate::Reg::read) this register and get [`hbn_time_l::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`hbn_time_l::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@hbn_time_l`] module"]
#[doc(alias = "hbn_time_l")]
pub type HbnTimeL = crate::Reg<hbn_time_l::HbnTimeLSpec>;
#[doc = "HBN_TIME_L register"]
pub mod hbn_time_l;
#[doc = "hbn_time_h (rw) register accessor: HBN_TIME_H register\n\nYou can [`read`](crate::Reg::read) this register and get [`hbn_time_h::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`hbn_time_h::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@hbn_time_h`] module"]
#[doc(alias = "hbn_time_h")]
pub type HbnTimeH = crate::Reg<hbn_time_h::HbnTimeHSpec>;
#[doc = "HBN_TIME_H register"]
pub mod hbn_time_h;
#[doc = "rtc_time_l (rw) register accessor: RTC_TIME_L register\n\nYou can [`read`](crate::Reg::read) this register and get [`rtc_time_l::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rtc_time_l::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rtc_time_l`] module"]
#[doc(alias = "rtc_time_l")]
pub type RtcTimeL = crate::Reg<rtc_time_l::RtcTimeLSpec>;
#[doc = "RTC_TIME_L register"]
pub mod rtc_time_l;
#[doc = "rtc_time_h (rw) register accessor: RTC_TIME_H register\n\nYou can [`read`](crate::Reg::read) this register and get [`rtc_time_h::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rtc_time_h::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rtc_time_h`] module"]
#[doc(alias = "rtc_time_h")]
pub type RtcTimeH = crate::Reg<rtc_time_h::RtcTimeHSpec>;
#[doc = "RTC_TIME_H register"]
pub mod rtc_time_h;
#[doc = "hbn_irq_mode (rw) register accessor: HBN_IRQ_MODE register\n\nYou can [`read`](crate::Reg::read) this register and get [`hbn_irq_mode::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`hbn_irq_mode::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@hbn_irq_mode`] module"]
#[doc(alias = "hbn_irq_mode")]
pub type HbnIrqMode = crate::Reg<hbn_irq_mode::HbnIrqModeSpec>;
#[doc = "HBN_IRQ_MODE register"]
pub mod hbn_irq_mode;
#[doc = "hbn_irq_stat (rw) register accessor: HBN_IRQ_STAT register\n\nYou can [`read`](crate::Reg::read) this register and get [`hbn_irq_stat::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`hbn_irq_stat::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@hbn_irq_stat`] module"]
#[doc(alias = "hbn_irq_stat")]
pub type HbnIrqStat = crate::Reg<hbn_irq_stat::HbnIrqStatSpec>;
#[doc = "HBN_IRQ_STAT register"]
pub mod hbn_irq_stat;
#[doc = "hbn_irq_clr (rw) register accessor: HBN_IRQ_CLR register\n\nYou can [`read`](crate::Reg::read) this register and get [`hbn_irq_clr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`hbn_irq_clr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@hbn_irq_clr`] module"]
#[doc(alias = "hbn_irq_clr")]
pub type HbnIrqClr = crate::Reg<hbn_irq_clr::HbnIrqClrSpec>;
#[doc = "HBN_IRQ_CLR register"]
pub mod hbn_irq_clr;
#[doc = "hbn_pir_cfg (rw) register accessor: HBN_PIR_CFG register\n\nYou can [`read`](crate::Reg::read) this register and get [`hbn_pir_cfg::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`hbn_pir_cfg::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@hbn_pir_cfg`] module"]
#[doc(alias = "hbn_pir_cfg")]
pub type HbnPirCfg = crate::Reg<hbn_pir_cfg::HbnPirCfgSpec>;
#[doc = "HBN_PIR_CFG register"]
pub mod hbn_pir_cfg;
#[doc = "hbn_pir_vth (rw) register accessor: HBN_PIR_VTH register\n\nYou can [`read`](crate::Reg::read) this register and get [`hbn_pir_vth::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`hbn_pir_vth::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@hbn_pir_vth`] module"]
#[doc(alias = "hbn_pir_vth")]
pub type HbnPirVth = crate::Reg<hbn_pir_vth::HbnPirVthSpec>;
#[doc = "HBN_PIR_VTH register"]
pub mod hbn_pir_vth;
#[doc = "hbn_pir_interval (rw) register accessor: HBN_PIR_INTERVAL register\n\nYou can [`read`](crate::Reg::read) this register and get [`hbn_pir_interval::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`hbn_pir_interval::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@hbn_pir_interval`] module"]
#[doc(alias = "hbn_pir_interval")]
pub type HbnPirInterval = crate::Reg<hbn_pir_interval::HbnPirIntervalSpec>;
#[doc = "HBN_PIR_INTERVAL register"]
pub mod hbn_pir_interval;
#[doc = "hbn_bor_cfg (rw) register accessor: HBN_BOR_CFG register\n\nYou can [`read`](crate::Reg::read) this register and get [`hbn_bor_cfg::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`hbn_bor_cfg::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@hbn_bor_cfg`] module"]
#[doc(alias = "hbn_bor_cfg")]
pub type HbnBorCfg = crate::Reg<hbn_bor_cfg::HbnBorCfgSpec>;
#[doc = "HBN_BOR_CFG register"]
pub mod hbn_bor_cfg;
#[doc = "hbn_glb (rw) register accessor: HBN_GLB register\n\nYou can [`read`](crate::Reg::read) this register and get [`hbn_glb::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`hbn_glb::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@hbn_glb`] module"]
#[doc(alias = "hbn_glb")]
pub type HbnGlb = crate::Reg<hbn_glb::HbnGlbSpec>;
#[doc = "HBN_GLB register"]
pub mod hbn_glb;
#[doc = "hbn_sram (rw) register accessor: HBN_SRAM register\n\nYou can [`read`](crate::Reg::read) this register and get [`hbn_sram::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`hbn_sram::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@hbn_sram`] module"]
#[doc(alias = "hbn_sram")]
pub type HbnSram = crate::Reg<hbn_sram::HbnSramSpec>;
#[doc = "HBN_SRAM register"]
pub mod hbn_sram;
#[doc = "hbn_pad_ctrl_0 (rw) register accessor: HBN_PAD_CTRL_0 register\n\nYou can [`read`](crate::Reg::read) this register and get [`hbn_pad_ctrl_0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`hbn_pad_ctrl_0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@hbn_pad_ctrl_0`] module"]
#[doc(alias = "hbn_pad_ctrl_0")]
pub type HbnPadCtrl0 = crate::Reg<hbn_pad_ctrl_0::HbnPadCtrl0Spec>;
#[doc = "HBN_PAD_CTRL_0 register"]
pub mod hbn_pad_ctrl_0;
#[doc = "hbn_pad_ctrl_1 (rw) register accessor: HBN_PAD_CTRL_1 register\n\nYou can [`read`](crate::Reg::read) this register and get [`hbn_pad_ctrl_1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`hbn_pad_ctrl_1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@hbn_pad_ctrl_1`] module"]
#[doc(alias = "hbn_pad_ctrl_1")]
pub type HbnPadCtrl1 = crate::Reg<hbn_pad_ctrl_1::HbnPadCtrl1Spec>;
#[doc = "HBN_PAD_CTRL_1 register"]
pub mod hbn_pad_ctrl_1;
#[doc = "vbat_ldo (rw) register accessor: vbat_ldo register\n\nYou can [`read`](crate::Reg::read) this register and get [`vbat_ldo::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`vbat_ldo::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@vbat_ldo`] module"]
#[doc(alias = "vbat_ldo")]
pub type VbatLdo = crate::Reg<vbat_ldo::VbatLdoSpec>;
#[doc = "vbat_ldo register"]
pub mod vbat_ldo;
#[doc = "hbn_rsv0 (rw) register accessor: HBN_RSV0 register\n\nYou can [`read`](crate::Reg::read) this register and get [`hbn_rsv0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`hbn_rsv0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@hbn_rsv0`] module"]
#[doc(alias = "hbn_rsv0")]
pub type HbnRsv0 = crate::Reg<hbn_rsv0::HbnRsv0Spec>;
#[doc = "HBN_RSV0 register"]
pub mod hbn_rsv0;
#[doc = "hbn_rsv1 (rw) register accessor: HBN_RSV1 register\n\nYou can [`read`](crate::Reg::read) this register and get [`hbn_rsv1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`hbn_rsv1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@hbn_rsv1`] module"]
#[doc(alias = "hbn_rsv1")]
pub type HbnRsv1 = crate::Reg<hbn_rsv1::HbnRsv1Spec>;
#[doc = "HBN_RSV1 register"]
pub mod hbn_rsv1;
#[doc = "hbn_rsv2 (rw) register accessor: HBN_RSV2 register\n\nYou can [`read`](crate::Reg::read) this register and get [`hbn_rsv2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`hbn_rsv2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@hbn_rsv2`] module"]
#[doc(alias = "hbn_rsv2")]
pub type HbnRsv2 = crate::Reg<hbn_rsv2::HbnRsv2Spec>;
#[doc = "HBN_RSV2 register"]
pub mod hbn_rsv2;
#[doc = "hbn_rsv3 (rw) register accessor: HBN_RSV3 register\n\nYou can [`read`](crate::Reg::read) this register and get [`hbn_rsv3::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`hbn_rsv3::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@hbn_rsv3`] module"]
#[doc(alias = "hbn_rsv3")]
pub type HbnRsv3 = crate::Reg<hbn_rsv3::HbnRsv3Spec>;
#[doc = "HBN_RSV3 register"]
pub mod hbn_rsv3;
#[doc = "rc32k_ctrl0 (rw) register accessor: rc32k_ctrl0 register\n\nYou can [`read`](crate::Reg::read) this register and get [`rc32k_ctrl0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rc32k_ctrl0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rc32k_ctrl0`] module"]
#[doc(alias = "rc32k_ctrl0")]
pub type Rc32kCtrl0 = crate::Reg<rc32k_ctrl0::Rc32kCtrl0Spec>;
#[doc = "rc32k_ctrl0 register"]
pub mod rc32k_ctrl0;
#[doc = "xtal32k (rw) register accessor: xtal32k register\n\nYou can [`read`](crate::Reg::read) this register and get [`xtal32k::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`xtal32k::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@xtal32k`] module"]
#[doc(alias = "xtal32k")]
pub type Xtal32k = crate::Reg<xtal32k::Xtal32kSpec>;
#[doc = "xtal32k register"]
pub mod xtal32k;
#[doc = "rtc_control_0 (rw) register accessor: Real-Time Clock control and reset register 0\n\nYou can [`read`](crate::Reg::read) this register and get [`rtc_control_0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rtc_control_0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rtc_control_0`] module"]
#[doc(alias = "rtc_control_0")]
pub type RtcControl0 = crate::Reg<rtc_control_0::RtcControl0Spec>;
#[doc = "Real-Time Clock control and reset register 0"]
pub mod rtc_control_0;
#[doc = "rtc_control_1 (rw) register accessor: Real-Time Clock control and reset register 1\n\nYou can [`read`](crate::Reg::read) this register and get [`rtc_control_1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rtc_control_1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rtc_control_1`] module"]
#[doc(alias = "rtc_control_1")]
pub type RtcControl1 = crate::Reg<rtc_control_1::RtcControl1Spec>;
#[doc = "Real-Time Clock control and reset register 1"]
pub mod rtc_control_1;
