#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    chdata: [Chdata; 4],
    ch_tx_conf0: [ChTxConf0; 2],
    ch_rx_conf0: (),
    _reserved3: [u8; 0x04],
    ch_rx_conf1: (),
    _reserved4: [u8; 0x0c],
    ch_tx_status: [ChTxStatus; 2],
    ch_rx_status: [ChRxStatus; 2],
    int_raw: IntRaw,
    int_st: IntSt,
    int_ena: IntEna,
    int_clr: IntClr,
    chcarrier_duty: [ChcarrierDuty; 2],
    ch_rx_carrier_rm: [ChRxCarrierRm; 2],
    ch_tx_lim: [ChTxLim; 2],
    ch_rx_lim: [ChRxLim; 2],
    sys_conf: SysConf,
    tx_sim: TxSim,
    ref_cnt_rst: RefCntRst,
    _reserved17: [u8; 0x58],
    date: Date,
}
impl RegisterBlock {
    #[doc = "0x00..0x10 - RMT_CH%sDATA_REG."]
    #[inline(always)]
    pub const fn chdata(&self, n: usize) -> &Chdata {
        &self.chdata[n]
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x00..0x10 - RMT_CH%sDATA_REG."]
    #[inline(always)]
    pub fn chdata_iter(&self) -> impl Iterator<Item = &Chdata> {
        self.chdata.iter()
    }
    #[doc = "0x00 - RMT_CH0DATA_REG."]
    #[inline(always)]
    pub const fn ch0data(&self) -> &Chdata {
        self.chdata(0)
    }
    #[doc = "0x04 - RMT_CH1DATA_REG."]
    #[inline(always)]
    pub const fn ch1data(&self) -> &Chdata {
        self.chdata(1)
    }
    #[doc = "0x08 - RMT_CH2DATA_REG."]
    #[inline(always)]
    pub const fn ch2data(&self) -> &Chdata {
        self.chdata(2)
    }
    #[doc = "0x0c - RMT_CH3DATA_REG."]
    #[inline(always)]
    pub const fn ch3data(&self) -> &Chdata {
        self.chdata(3)
    }
    #[doc = "0x10..0x18 - RMT_CH%sCONF%s_REG."]
    #[inline(always)]
    pub const fn ch_tx_conf0(&self, n: usize) -> &ChTxConf0 {
        &self.ch_tx_conf0[n]
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x10..0x18 - RMT_CH%sCONF%s_REG."]
    #[inline(always)]
    pub fn ch_tx_conf0_iter(&self) -> impl Iterator<Item = &ChTxConf0> {
        self.ch_tx_conf0.iter()
    }
    #[doc = "0x10 - RMT_CH0CONF0_REG."]
    #[inline(always)]
    pub const fn ch0_tx_conf0(&self) -> &ChTxConf0 {
        self.ch_tx_conf0(0)
    }
    #[doc = "0x14 - RMT_CH1CONF1_REG."]
    #[inline(always)]
    pub const fn ch1_tx_conf0(&self) -> &ChTxConf0 {
        self.ch_tx_conf0(1)
    }
    #[doc = "0x18..0x20 - RMT_CH2CONF0_REG."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is the index of register in the array. `n == 0` corresponds to `CH2_RX_CONF0` register.</div>"]
    #[inline(always)]
    pub const fn ch_rx_conf0(&self, n: usize) -> &ChRxConf0 {
        #[allow(clippy::no_effect)]
        [(); 2][n];
        unsafe { &*core::ptr::from_ref(self).cast::<u8>().add(24).add(8 * n).cast() }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x18..0x20 - RMT_CH2CONF0_REG."]
    #[inline(always)]
    pub fn ch_rx_conf0_iter(&self) -> impl Iterator<Item = &ChRxConf0> {
        (0..2).map(move |n| unsafe { &*core::ptr::from_ref(self).cast::<u8>().add(24).add(8 * n).cast() })
    }
    #[doc = "0x18 - RMT_CH2CONF0_REG."]
    #[inline(always)]
    pub const fn ch2_rx_conf0(&self) -> &ChRxConf0 {
        self.ch_rx_conf0(0)
    }
    #[doc = "0x20 - RMT_CH2CONF0_REG."]
    #[inline(always)]
    pub const fn ch3_rx_conf0(&self) -> &ChRxConf0 {
        self.ch_rx_conf0(1)
    }
    #[doc = "0x1c..0x24 - RMT_CH2CONF1_REG."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is the index of register in the array. `n == 0` corresponds to `CH2_RX_CONF1` register.</div>"]
    #[inline(always)]
    pub const fn ch_rx_conf1(&self, n: usize) -> &ChRxConf1 {
        #[allow(clippy::no_effect)]
        [(); 2][n];
        unsafe { &*core::ptr::from_ref(self).cast::<u8>().add(28).add(8 * n).cast() }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x1c..0x24 - RMT_CH2CONF1_REG."]
    #[inline(always)]
    pub fn ch_rx_conf1_iter(&self) -> impl Iterator<Item = &ChRxConf1> {
        (0..2).map(move |n| unsafe { &*core::ptr::from_ref(self).cast::<u8>().add(28).add(8 * n).cast() })
    }
    #[doc = "0x1c - RMT_CH2CONF1_REG."]
    #[inline(always)]
    pub const fn ch2_rx_conf1(&self) -> &ChRxConf1 {
        self.ch_rx_conf1(0)
    }
    #[doc = "0x24 - RMT_CH2CONF1_REG."]
    #[inline(always)]
    pub const fn ch3_rx_conf1(&self) -> &ChRxConf1 {
        self.ch_rx_conf1(1)
    }
    #[doc = "0x28..0x30 - RMT_CH%sSTATUS_REG."]
    #[inline(always)]
    pub const fn ch_tx_status(&self, n: usize) -> &ChTxStatus {
        &self.ch_tx_status[n]
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x28..0x30 - RMT_CH%sSTATUS_REG."]
    #[inline(always)]
    pub fn ch_tx_status_iter(&self) -> impl Iterator<Item = &ChTxStatus> {
        self.ch_tx_status.iter()
    }
    #[doc = "0x28 - RMT_CH0STATUS_REG."]
    #[inline(always)]
    pub const fn ch0_tx_status(&self) -> &ChTxStatus {
        self.ch_tx_status(0)
    }
    #[doc = "0x2c - RMT_CH1STATUS_REG."]
    #[inline(always)]
    pub const fn ch1_tx_status(&self) -> &ChTxStatus {
        self.ch_tx_status(1)
    }
    #[doc = "0x30..0x38 - RMT_CH2STATUS_REG."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is the index of register in the array. `n == 0` corresponds to `CH2_RX_STATUS` register.</div>"]
    #[inline(always)]
    pub const fn ch_rx_status(&self, n: usize) -> &ChRxStatus {
        &self.ch_rx_status[n]
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x30..0x38 - RMT_CH2STATUS_REG."]
    #[inline(always)]
    pub fn ch_rx_status_iter(&self) -> impl Iterator<Item = &ChRxStatus> {
        self.ch_rx_status.iter()
    }
    #[doc = "0x30 - RMT_CH2STATUS_REG."]
    #[inline(always)]
    pub const fn ch2_rx_status(&self) -> &ChRxStatus {
        self.ch_rx_status(0)
    }
    #[doc = "0x34 - RMT_CH2STATUS_REG."]
    #[inline(always)]
    pub const fn ch3_rx_status(&self) -> &ChRxStatus {
        self.ch_rx_status(1)
    }
    #[doc = "0x38 - RMT_INT_RAW_REG."]
    #[inline(always)]
    pub const fn int_raw(&self) -> &IntRaw {
        &self.int_raw
    }
    #[doc = "0x3c - RMT_INT_ST_REG."]
    #[inline(always)]
    pub const fn int_st(&self) -> &IntSt {
        &self.int_st
    }
    #[doc = "0x40 - RMT_INT_ENA_REG."]
    #[inline(always)]
    pub const fn int_ena(&self) -> &IntEna {
        &self.int_ena
    }
    #[doc = "0x44 - RMT_INT_CLR_REG."]
    #[inline(always)]
    pub const fn int_clr(&self) -> &IntClr {
        &self.int_clr
    }
    #[doc = "0x48..0x50 - RMT_CH%sCARRIER_DUTY_REG."]
    #[inline(always)]
    pub const fn chcarrier_duty(&self, n: usize) -> &ChcarrierDuty {
        &self.chcarrier_duty[n]
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x48..0x50 - RMT_CH%sCARRIER_DUTY_REG."]
    #[inline(always)]
    pub fn chcarrier_duty_iter(&self) -> impl Iterator<Item = &ChcarrierDuty> {
        self.chcarrier_duty.iter()
    }
    #[doc = "0x48 - RMT_CH0CARRIER_DUTY_REG."]
    #[inline(always)]
    pub const fn ch0carrier_duty(&self) -> &ChcarrierDuty {
        self.chcarrier_duty(0)
    }
    #[doc = "0x4c - RMT_CH1CARRIER_DUTY_REG."]
    #[inline(always)]
    pub const fn ch1carrier_duty(&self) -> &ChcarrierDuty {
        self.chcarrier_duty(1)
    }
    #[doc = "0x50..0x58 - RMT_CH2_RX_CARRIER_RM_REG."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is the index of register in the array. `n == 0` corresponds to `CH2_RX_CARRIER_RM` register.</div>"]
    #[inline(always)]
    pub const fn ch_rx_carrier_rm(&self, n: usize) -> &ChRxCarrierRm {
        &self.ch_rx_carrier_rm[n]
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x50..0x58 - RMT_CH2_RX_CARRIER_RM_REG."]
    #[inline(always)]
    pub fn ch_rx_carrier_rm_iter(&self) -> impl Iterator<Item = &ChRxCarrierRm> {
        self.ch_rx_carrier_rm.iter()
    }
    #[doc = "0x50 - RMT_CH2_RX_CARRIER_RM_REG."]
    #[inline(always)]
    pub const fn ch2_rx_carrier_rm(&self) -> &ChRxCarrierRm {
        self.ch_rx_carrier_rm(0)
    }
    #[doc = "0x54 - RMT_CH2_RX_CARRIER_RM_REG."]
    #[inline(always)]
    pub const fn ch3_rx_carrier_rm(&self) -> &ChRxCarrierRm {
        self.ch_rx_carrier_rm(1)
    }
    #[doc = "0x58..0x60 - RMT_CH%s_TX_LIM_REG."]
    #[inline(always)]
    pub const fn ch_tx_lim(&self, n: usize) -> &ChTxLim {
        &self.ch_tx_lim[n]
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x58..0x60 - RMT_CH%s_TX_LIM_REG."]
    #[inline(always)]
    pub fn ch_tx_lim_iter(&self) -> impl Iterator<Item = &ChTxLim> {
        self.ch_tx_lim.iter()
    }
    #[doc = "0x58 - RMT_CH0_TX_LIM_REG."]
    #[inline(always)]
    pub const fn ch0_tx_lim(&self) -> &ChTxLim {
        self.ch_tx_lim(0)
    }
    #[doc = "0x5c - RMT_CH1_TX_LIM_REG."]
    #[inline(always)]
    pub const fn ch1_tx_lim(&self) -> &ChTxLim {
        self.ch_tx_lim(1)
    }
    #[doc = "0x60..0x68 - RMT_CH2_RX_LIM_REG."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is the index of register in the array. `n == 0` corresponds to `CH2_RX_LIM` register.</div>"]
    #[inline(always)]
    pub const fn ch_rx_lim(&self, n: usize) -> &ChRxLim {
        &self.ch_rx_lim[n]
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x60..0x68 - RMT_CH2_RX_LIM_REG."]
    #[inline(always)]
    pub fn ch_rx_lim_iter(&self) -> impl Iterator<Item = &ChRxLim> {
        self.ch_rx_lim.iter()
    }
    #[doc = "0x60 - RMT_CH2_RX_LIM_REG."]
    #[inline(always)]
    pub const fn ch2_rx_lim(&self) -> &ChRxLim {
        self.ch_rx_lim(0)
    }
    #[doc = "0x64 - RMT_CH2_RX_LIM_REG."]
    #[inline(always)]
    pub const fn ch3_rx_lim(&self) -> &ChRxLim {
        self.ch_rx_lim(1)
    }
    #[doc = "0x68 - RMT_SYS_CONF_REG."]
    #[inline(always)]
    pub const fn sys_conf(&self) -> &SysConf {
        &self.sys_conf
    }
    #[doc = "0x6c - RMT_TX_SIM_REG."]
    #[inline(always)]
    pub const fn tx_sim(&self) -> &TxSim {
        &self.tx_sim
    }
    #[doc = "0x70 - RMT_REF_CNT_RST_REG."]
    #[inline(always)]
    pub const fn ref_cnt_rst(&self) -> &RefCntRst {
        &self.ref_cnt_rst
    }
    #[doc = "0xcc - RMT_DATE_REG."]
    #[inline(always)]
    pub const fn date(&self) -> &Date {
        &self.date
    }
}
#[doc = "CHDATA (rw) register accessor: RMT_CH%sDATA_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`chdata::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`chdata::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@chdata`] module"]
#[doc(alias = "CHDATA")]
pub type Chdata = crate::Reg<chdata::ChdataSpec>;
#[doc = "RMT_CH%sDATA_REG."]
pub mod chdata;
#[doc = "CH_TX_CONF0 (rw) register accessor: RMT_CH%sCONF%s_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`ch_tx_conf0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ch_tx_conf0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ch_tx_conf0`] module"]
#[doc(alias = "CH_TX_CONF0")]
pub type ChTxConf0 = crate::Reg<ch_tx_conf0::ChTxConf0Spec>;
#[doc = "RMT_CH%sCONF%s_REG."]
pub mod ch_tx_conf0;
#[doc = "CH_RX_CONF0 (rw) register accessor: RMT_CH2CONF0_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`ch_rx_conf0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ch_rx_conf0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ch_rx_conf0`] module"]
#[doc(alias = "CH_RX_CONF0")]
pub type ChRxConf0 = crate::Reg<ch_rx_conf0::ChRxConf0Spec>;
#[doc = "RMT_CH2CONF0_REG."]
pub mod ch_rx_conf0;
#[doc = "CH_RX_CONF1 (rw) register accessor: RMT_CH2CONF1_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`ch_rx_conf1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ch_rx_conf1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ch_rx_conf1`] module"]
#[doc(alias = "CH_RX_CONF1")]
pub type ChRxConf1 = crate::Reg<ch_rx_conf1::ChRxConf1Spec>;
#[doc = "RMT_CH2CONF1_REG."]
pub mod ch_rx_conf1;
#[doc = "CH_TX_STATUS (r) register accessor: RMT_CH%sSTATUS_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`ch_tx_status::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ch_tx_status`] module"]
#[doc(alias = "CH_TX_STATUS")]
pub type ChTxStatus = crate::Reg<ch_tx_status::ChTxStatusSpec>;
#[doc = "RMT_CH%sSTATUS_REG."]
pub mod ch_tx_status;
#[doc = "CH_RX_STATUS (r) register accessor: RMT_CH2STATUS_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`ch_rx_status::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ch_rx_status`] module"]
#[doc(alias = "CH_RX_STATUS")]
pub type ChRxStatus = crate::Reg<ch_rx_status::ChRxStatusSpec>;
#[doc = "RMT_CH2STATUS_REG."]
pub mod ch_rx_status;
#[doc = "INT_RAW (rw) register accessor: RMT_INT_RAW_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`int_raw::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`int_raw::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@int_raw`] module"]
#[doc(alias = "INT_RAW")]
pub type IntRaw = crate::Reg<int_raw::IntRawSpec>;
#[doc = "RMT_INT_RAW_REG."]
pub mod int_raw;
#[doc = "INT_ST (r) register accessor: RMT_INT_ST_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`int_st::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@int_st`] module"]
#[doc(alias = "INT_ST")]
pub type IntSt = crate::Reg<int_st::IntStSpec>;
#[doc = "RMT_INT_ST_REG."]
pub mod int_st;
#[doc = "INT_ENA (rw) register accessor: RMT_INT_ENA_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`int_ena::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`int_ena::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@int_ena`] module"]
#[doc(alias = "INT_ENA")]
pub type IntEna = crate::Reg<int_ena::IntEnaSpec>;
#[doc = "RMT_INT_ENA_REG."]
pub mod int_ena;
#[doc = "INT_CLR (w) register accessor: RMT_INT_CLR_REG.\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`int_clr::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@int_clr`] module"]
#[doc(alias = "INT_CLR")]
pub type IntClr = crate::Reg<int_clr::IntClrSpec>;
#[doc = "RMT_INT_CLR_REG."]
pub mod int_clr;
#[doc = "CHCARRIER_DUTY (rw) register accessor: RMT_CH%sCARRIER_DUTY_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`chcarrier_duty::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`chcarrier_duty::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@chcarrier_duty`] module"]
#[doc(alias = "CHCARRIER_DUTY")]
pub type ChcarrierDuty = crate::Reg<chcarrier_duty::ChcarrierDutySpec>;
#[doc = "RMT_CH%sCARRIER_DUTY_REG."]
pub mod chcarrier_duty;
#[doc = "CH_RX_CARRIER_RM (rw) register accessor: RMT_CH2_RX_CARRIER_RM_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`ch_rx_carrier_rm::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ch_rx_carrier_rm::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ch_rx_carrier_rm`] module"]
#[doc(alias = "CH_RX_CARRIER_RM")]
pub type ChRxCarrierRm = crate::Reg<ch_rx_carrier_rm::ChRxCarrierRmSpec>;
#[doc = "RMT_CH2_RX_CARRIER_RM_REG."]
pub mod ch_rx_carrier_rm;
#[doc = "CH_TX_LIM (rw) register accessor: RMT_CH%s_TX_LIM_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`ch_tx_lim::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ch_tx_lim::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ch_tx_lim`] module"]
#[doc(alias = "CH_TX_LIM")]
pub type ChTxLim = crate::Reg<ch_tx_lim::ChTxLimSpec>;
#[doc = "RMT_CH%s_TX_LIM_REG."]
pub mod ch_tx_lim;
#[doc = "CH_RX_LIM (rw) register accessor: RMT_CH2_RX_LIM_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`ch_rx_lim::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ch_rx_lim::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ch_rx_lim`] module"]
#[doc(alias = "CH_RX_LIM")]
pub type ChRxLim = crate::Reg<ch_rx_lim::ChRxLimSpec>;
#[doc = "RMT_CH2_RX_LIM_REG."]
pub mod ch_rx_lim;
#[doc = "SYS_CONF (rw) register accessor: RMT_SYS_CONF_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`sys_conf::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`sys_conf::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@sys_conf`] module"]
#[doc(alias = "SYS_CONF")]
pub type SysConf = crate::Reg<sys_conf::SysConfSpec>;
#[doc = "RMT_SYS_CONF_REG."]
pub mod sys_conf;
#[doc = "TX_SIM (rw) register accessor: RMT_TX_SIM_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`tx_sim::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tx_sim::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tx_sim`] module"]
#[doc(alias = "TX_SIM")]
pub type TxSim = crate::Reg<tx_sim::TxSimSpec>;
#[doc = "RMT_TX_SIM_REG."]
pub mod tx_sim;
#[doc = "REF_CNT_RST (w) register accessor: RMT_REF_CNT_RST_REG.\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ref_cnt_rst::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ref_cnt_rst`] module"]
#[doc(alias = "REF_CNT_RST")]
pub type RefCntRst = crate::Reg<ref_cnt_rst::RefCntRstSpec>;
#[doc = "RMT_REF_CNT_RST_REG."]
pub mod ref_cnt_rst;
#[doc = "DATE (rw) register accessor: RMT_DATE_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`date::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`date::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@date`] module"]
#[doc(alias = "DATE")]
pub type Date = crate::Reg<date::DateSpec>;
#[doc = "RMT_DATE_REG."]
pub mod date;
