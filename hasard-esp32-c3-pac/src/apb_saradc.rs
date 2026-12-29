#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    ctrl: Ctrl,
    ctrl2: Ctrl2,
    filter_ctrl1: FilterCtrl1,
    fsm_wait: FsmWait,
    sar1_status: Sar1Status,
    sar2_status: Sar2Status,
    sar_patt_tab1: SarPattTab1,
    sar_patt_tab2: SarPattTab2,
    onetime_sample: OnetimeSample,
    arb_ctrl: ArbCtrl,
    filter_ctrl0: FilterCtrl0,
    sar1data_status: Sar1dataStatus,
    sar2data_status: Sar2dataStatus,
    thres0_ctrl: Thres0Ctrl,
    thres1_ctrl: Thres1Ctrl,
    thres_ctrl: ThresCtrl,
    int_ena: IntEna,
    int_raw: IntRaw,
    int_st: IntSt,
    int_clr: IntClr,
    dma_conf: DmaConf,
    clkm_conf: ClkmConf,
    apb_tsens_ctrl: ApbTsensCtrl,
    tsens_ctrl2: TsensCtrl2,
    cali: Cali,
    _reserved25: [u8; 0x0398],
    ctrl_date: CtrlDate,
}
impl RegisterBlock {
    #[doc = "0x00 - digital saradc configure register"]
    #[inline(always)]
    pub const fn ctrl(&self) -> &Ctrl {
        &self.ctrl
    }
    #[doc = "0x04 - digital saradc configure register"]
    #[inline(always)]
    pub const fn ctrl2(&self) -> &Ctrl2 {
        &self.ctrl2
    }
    #[doc = "0x08 - digital saradc configure register"]
    #[inline(always)]
    pub const fn filter_ctrl1(&self) -> &FilterCtrl1 {
        &self.filter_ctrl1
    }
    #[doc = "0x0c - digital saradc configure register"]
    #[inline(always)]
    pub const fn fsm_wait(&self) -> &FsmWait {
        &self.fsm_wait
    }
    #[doc = "0x10 - digital saradc configure register"]
    #[inline(always)]
    pub const fn sar1_status(&self) -> &Sar1Status {
        &self.sar1_status
    }
    #[doc = "0x14 - digital saradc configure register"]
    #[inline(always)]
    pub const fn sar2_status(&self) -> &Sar2Status {
        &self.sar2_status
    }
    #[doc = "0x18 - digital saradc configure register"]
    #[inline(always)]
    pub const fn sar_patt_tab1(&self) -> &SarPattTab1 {
        &self.sar_patt_tab1
    }
    #[doc = "0x1c - digital saradc configure register"]
    #[inline(always)]
    pub const fn sar_patt_tab2(&self) -> &SarPattTab2 {
        &self.sar_patt_tab2
    }
    #[doc = "0x20 - digital saradc configure register"]
    #[inline(always)]
    pub const fn onetime_sample(&self) -> &OnetimeSample {
        &self.onetime_sample
    }
    #[doc = "0x24 - digital saradc configure register"]
    #[inline(always)]
    pub const fn arb_ctrl(&self) -> &ArbCtrl {
        &self.arb_ctrl
    }
    #[doc = "0x28 - digital saradc configure register"]
    #[inline(always)]
    pub const fn filter_ctrl0(&self) -> &FilterCtrl0 {
        &self.filter_ctrl0
    }
    #[doc = "0x2c - digital saradc configure register"]
    #[inline(always)]
    pub const fn sar1data_status(&self) -> &Sar1dataStatus {
        &self.sar1data_status
    }
    #[doc = "0x30 - digital saradc configure register"]
    #[inline(always)]
    pub const fn sar2data_status(&self) -> &Sar2dataStatus {
        &self.sar2data_status
    }
    #[doc = "0x34 - digital saradc configure register"]
    #[inline(always)]
    pub const fn thres0_ctrl(&self) -> &Thres0Ctrl {
        &self.thres0_ctrl
    }
    #[doc = "0x38 - digital saradc configure register"]
    #[inline(always)]
    pub const fn thres1_ctrl(&self) -> &Thres1Ctrl {
        &self.thres1_ctrl
    }
    #[doc = "0x3c - digital saradc configure register"]
    #[inline(always)]
    pub const fn thres_ctrl(&self) -> &ThresCtrl {
        &self.thres_ctrl
    }
    #[doc = "0x40 - digital saradc int register"]
    #[inline(always)]
    pub const fn int_ena(&self) -> &IntEna {
        &self.int_ena
    }
    #[doc = "0x44 - digital saradc int register"]
    #[inline(always)]
    pub const fn int_raw(&self) -> &IntRaw {
        &self.int_raw
    }
    #[doc = "0x48 - digital saradc int register"]
    #[inline(always)]
    pub const fn int_st(&self) -> &IntSt {
        &self.int_st
    }
    #[doc = "0x4c - digital saradc int register"]
    #[inline(always)]
    pub const fn int_clr(&self) -> &IntClr {
        &self.int_clr
    }
    #[doc = "0x50 - digital saradc configure register"]
    #[inline(always)]
    pub const fn dma_conf(&self) -> &DmaConf {
        &self.dma_conf
    }
    #[doc = "0x54 - digital saradc configure register"]
    #[inline(always)]
    pub const fn clkm_conf(&self) -> &ClkmConf {
        &self.clkm_conf
    }
    #[doc = "0x58 - digital tsens configure register"]
    #[inline(always)]
    pub const fn apb_tsens_ctrl(&self) -> &ApbTsensCtrl {
        &self.apb_tsens_ctrl
    }
    #[doc = "0x5c - digital tsens configure register"]
    #[inline(always)]
    pub const fn tsens_ctrl2(&self) -> &TsensCtrl2 {
        &self.tsens_ctrl2
    }
    #[doc = "0x60 - digital saradc configure register"]
    #[inline(always)]
    pub const fn cali(&self) -> &Cali {
        &self.cali
    }
    #[doc = "0x3fc - version"]
    #[inline(always)]
    pub const fn ctrl_date(&self) -> &CtrlDate {
        &self.ctrl_date
    }
}
#[doc = "CTRL (rw) register accessor: digital saradc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`ctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctrl`] module"]
#[doc(alias = "CTRL")]
pub type Ctrl = crate::Reg<ctrl::CtrlSpec>;
#[doc = "digital saradc configure register"]
pub mod ctrl;
#[doc = "CTRL2 (rw) register accessor: digital saradc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`ctrl2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctrl2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctrl2`] module"]
#[doc(alias = "CTRL2")]
pub type Ctrl2 = crate::Reg<ctrl2::Ctrl2Spec>;
#[doc = "digital saradc configure register"]
pub mod ctrl2;
#[doc = "FILTER_CTRL1 (rw) register accessor: digital saradc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`filter_ctrl1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`filter_ctrl1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@filter_ctrl1`] module"]
#[doc(alias = "FILTER_CTRL1")]
pub type FilterCtrl1 = crate::Reg<filter_ctrl1::FilterCtrl1Spec>;
#[doc = "digital saradc configure register"]
pub mod filter_ctrl1;
#[doc = "FSM_WAIT (rw) register accessor: digital saradc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`fsm_wait::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`fsm_wait::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@fsm_wait`] module"]
#[doc(alias = "FSM_WAIT")]
pub type FsmWait = crate::Reg<fsm_wait::FsmWaitSpec>;
#[doc = "digital saradc configure register"]
pub mod fsm_wait;
#[doc = "SAR1_STATUS (r) register accessor: digital saradc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`sar1_status::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@sar1_status`] module"]
#[doc(alias = "SAR1_STATUS")]
pub type Sar1Status = crate::Reg<sar1_status::Sar1StatusSpec>;
#[doc = "digital saradc configure register"]
pub mod sar1_status;
#[doc = "SAR2_STATUS (r) register accessor: digital saradc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`sar2_status::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@sar2_status`] module"]
#[doc(alias = "SAR2_STATUS")]
pub type Sar2Status = crate::Reg<sar2_status::Sar2StatusSpec>;
#[doc = "digital saradc configure register"]
pub mod sar2_status;
#[doc = "SAR_PATT_TAB1 (rw) register accessor: digital saradc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`sar_patt_tab1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`sar_patt_tab1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@sar_patt_tab1`] module"]
#[doc(alias = "SAR_PATT_TAB1")]
pub type SarPattTab1 = crate::Reg<sar_patt_tab1::SarPattTab1Spec>;
#[doc = "digital saradc configure register"]
pub mod sar_patt_tab1;
#[doc = "SAR_PATT_TAB2 (rw) register accessor: digital saradc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`sar_patt_tab2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`sar_patt_tab2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@sar_patt_tab2`] module"]
#[doc(alias = "SAR_PATT_TAB2")]
pub type SarPattTab2 = crate::Reg<sar_patt_tab2::SarPattTab2Spec>;
#[doc = "digital saradc configure register"]
pub mod sar_patt_tab2;
#[doc = "ONETIME_SAMPLE (rw) register accessor: digital saradc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`onetime_sample::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`onetime_sample::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@onetime_sample`] module"]
#[doc(alias = "ONETIME_SAMPLE")]
pub type OnetimeSample = crate::Reg<onetime_sample::OnetimeSampleSpec>;
#[doc = "digital saradc configure register"]
pub mod onetime_sample;
#[doc = "ARB_CTRL (rw) register accessor: digital saradc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`arb_ctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`arb_ctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@arb_ctrl`] module"]
#[doc(alias = "ARB_CTRL")]
pub type ArbCtrl = crate::Reg<arb_ctrl::ArbCtrlSpec>;
#[doc = "digital saradc configure register"]
pub mod arb_ctrl;
#[doc = "FILTER_CTRL0 (rw) register accessor: digital saradc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`filter_ctrl0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`filter_ctrl0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@filter_ctrl0`] module"]
#[doc(alias = "FILTER_CTRL0")]
pub type FilterCtrl0 = crate::Reg<filter_ctrl0::FilterCtrl0Spec>;
#[doc = "digital saradc configure register"]
pub mod filter_ctrl0;
#[doc = "SAR1DATA_STATUS (r) register accessor: digital saradc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`sar1data_status::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@sar1data_status`] module"]
#[doc(alias = "SAR1DATA_STATUS")]
pub type Sar1dataStatus = crate::Reg<sar1data_status::Sar1dataStatusSpec>;
#[doc = "digital saradc configure register"]
pub mod sar1data_status;
#[doc = "SAR2DATA_STATUS (r) register accessor: digital saradc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`sar2data_status::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@sar2data_status`] module"]
#[doc(alias = "SAR2DATA_STATUS")]
pub type Sar2dataStatus = crate::Reg<sar2data_status::Sar2dataStatusSpec>;
#[doc = "digital saradc configure register"]
pub mod sar2data_status;
#[doc = "THRES0_CTRL (rw) register accessor: digital saradc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`thres0_ctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`thres0_ctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@thres0_ctrl`] module"]
#[doc(alias = "THRES0_CTRL")]
pub type Thres0Ctrl = crate::Reg<thres0_ctrl::Thres0CtrlSpec>;
#[doc = "digital saradc configure register"]
pub mod thres0_ctrl;
#[doc = "THRES1_CTRL (rw) register accessor: digital saradc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`thres1_ctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`thres1_ctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@thres1_ctrl`] module"]
#[doc(alias = "THRES1_CTRL")]
pub type Thres1Ctrl = crate::Reg<thres1_ctrl::Thres1CtrlSpec>;
#[doc = "digital saradc configure register"]
pub mod thres1_ctrl;
#[doc = "THRES_CTRL (rw) register accessor: digital saradc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`thres_ctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`thres_ctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@thres_ctrl`] module"]
#[doc(alias = "THRES_CTRL")]
pub type ThresCtrl = crate::Reg<thres_ctrl::ThresCtrlSpec>;
#[doc = "digital saradc configure register"]
pub mod thres_ctrl;
#[doc = "INT_ENA (rw) register accessor: digital saradc int register\n\nYou can [`read`](crate::Reg::read) this register and get [`int_ena::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`int_ena::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@int_ena`] module"]
#[doc(alias = "INT_ENA")]
pub type IntEna = crate::Reg<int_ena::IntEnaSpec>;
#[doc = "digital saradc int register"]
pub mod int_ena;
#[doc = "INT_RAW (r) register accessor: digital saradc int register\n\nYou can [`read`](crate::Reg::read) this register and get [`int_raw::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@int_raw`] module"]
#[doc(alias = "INT_RAW")]
pub type IntRaw = crate::Reg<int_raw::IntRawSpec>;
#[doc = "digital saradc int register"]
pub mod int_raw;
#[doc = "INT_ST (r) register accessor: digital saradc int register\n\nYou can [`read`](crate::Reg::read) this register and get [`int_st::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@int_st`] module"]
#[doc(alias = "INT_ST")]
pub type IntSt = crate::Reg<int_st::IntStSpec>;
#[doc = "digital saradc int register"]
pub mod int_st;
#[doc = "INT_CLR (w) register accessor: digital saradc int register\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`int_clr::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@int_clr`] module"]
#[doc(alias = "INT_CLR")]
pub type IntClr = crate::Reg<int_clr::IntClrSpec>;
#[doc = "digital saradc int register"]
pub mod int_clr;
#[doc = "DMA_CONF (rw) register accessor: digital saradc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_conf::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_conf::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma_conf`] module"]
#[doc(alias = "DMA_CONF")]
pub type DmaConf = crate::Reg<dma_conf::DmaConfSpec>;
#[doc = "digital saradc configure register"]
pub mod dma_conf;
#[doc = "CLKM_CONF (rw) register accessor: digital saradc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`clkm_conf::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`clkm_conf::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@clkm_conf`] module"]
#[doc(alias = "CLKM_CONF")]
pub type ClkmConf = crate::Reg<clkm_conf::ClkmConfSpec>;
#[doc = "digital saradc configure register"]
pub mod clkm_conf;
#[doc = "APB_TSENS_CTRL (rw) register accessor: digital tsens configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`apb_tsens_ctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`apb_tsens_ctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@apb_tsens_ctrl`] module"]
#[doc(alias = "APB_TSENS_CTRL")]
pub type ApbTsensCtrl = crate::Reg<apb_tsens_ctrl::ApbTsensCtrlSpec>;
#[doc = "digital tsens configure register"]
pub mod apb_tsens_ctrl;
#[doc = "TSENS_CTRL2 (rw) register accessor: digital tsens configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`tsens_ctrl2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tsens_ctrl2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tsens_ctrl2`] module"]
#[doc(alias = "TSENS_CTRL2")]
pub type TsensCtrl2 = crate::Reg<tsens_ctrl2::TsensCtrl2Spec>;
#[doc = "digital tsens configure register"]
pub mod tsens_ctrl2;
#[doc = "CALI (rw) register accessor: digital saradc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`cali::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cali::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cali`] module"]
#[doc(alias = "CALI")]
pub type Cali = crate::Reg<cali::CaliSpec>;
#[doc = "digital saradc configure register"]
pub mod cali;
#[doc = "CTRL_DATE (rw) register accessor: version\n\nYou can [`read`](crate::Reg::read) this register and get [`ctrl_date::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctrl_date::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctrl_date`] module"]
#[doc(alias = "CTRL_DATE")]
pub type CtrlDate = crate::Reg<ctrl_date::CtrlDateSpec>;
#[doc = "version"]
pub mod ctrl_date;
