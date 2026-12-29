#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    mode: Mode,
    cmd: Cmd,
    status: Status,
    int_raw: IntRaw,
    int_ena: IntEna,
    _reserved5: [u8; 0x04],
    bus_timing_0: BusTiming0,
    bus_timing_1: BusTiming1,
    _reserved7: [u8; 0x0c],
    arb_lost_cap: ArbLostCap,
    err_code_cap: ErrCodeCap,
    err_warning_limit: ErrWarningLimit,
    rx_err_cnt: RxErrCnt,
    tx_err_cnt: TxErrCnt,
    data_0: Data0,
    data_1: Data1,
    data_2: Data2,
    data_3: Data3,
    data_4: Data4,
    data_5: Data5,
    data_6: Data6,
    data_7: Data7,
    data_8: Data8,
    data_9: Data9,
    data_10: Data10,
    data_11: Data11,
    data_12: Data12,
    rx_message_cnt: RxMessageCnt,
    _reserved26: [u8; 0x04],
    clock_divider: ClockDivider,
}
impl RegisterBlock {
    #[doc = "0x00 - Mode Register"]
    #[inline(always)]
    pub const fn mode(&self) -> &Mode {
        &self.mode
    }
    #[doc = "0x04 - Command Register"]
    #[inline(always)]
    pub const fn cmd(&self) -> &Cmd {
        &self.cmd
    }
    #[doc = "0x08 - Status register"]
    #[inline(always)]
    pub const fn status(&self) -> &Status {
        &self.status
    }
    #[doc = "0x0c - Interrupt Register"]
    #[inline(always)]
    pub const fn int_raw(&self) -> &IntRaw {
        &self.int_raw
    }
    #[doc = "0x10 - Interrupt Enable Register"]
    #[inline(always)]
    pub const fn int_ena(&self) -> &IntEna {
        &self.int_ena
    }
    #[doc = "0x18 - Bus Timing Register 0"]
    #[inline(always)]
    pub const fn bus_timing_0(&self) -> &BusTiming0 {
        &self.bus_timing_0
    }
    #[doc = "0x1c - Bus Timing Register 1"]
    #[inline(always)]
    pub const fn bus_timing_1(&self) -> &BusTiming1 {
        &self.bus_timing_1
    }
    #[doc = "0x2c - Arbitration Lost Capture Register"]
    #[inline(always)]
    pub const fn arb_lost_cap(&self) -> &ArbLostCap {
        &self.arb_lost_cap
    }
    #[doc = "0x30 - Error Code Capture Register"]
    #[inline(always)]
    pub const fn err_code_cap(&self) -> &ErrCodeCap {
        &self.err_code_cap
    }
    #[doc = "0x34 - Error Warning Limit Register"]
    #[inline(always)]
    pub const fn err_warning_limit(&self) -> &ErrWarningLimit {
        &self.err_warning_limit
    }
    #[doc = "0x38 - Receive Error Counter Register"]
    #[inline(always)]
    pub const fn rx_err_cnt(&self) -> &RxErrCnt {
        &self.rx_err_cnt
    }
    #[doc = "0x3c - Transmit Error Counter Register"]
    #[inline(always)]
    pub const fn tx_err_cnt(&self) -> &TxErrCnt {
        &self.tx_err_cnt
    }
    #[doc = "0x40 - Data register 0"]
    #[inline(always)]
    pub const fn data_0(&self) -> &Data0 {
        &self.data_0
    }
    #[doc = "0x44 - Data register 1"]
    #[inline(always)]
    pub const fn data_1(&self) -> &Data1 {
        &self.data_1
    }
    #[doc = "0x48 - Data register 2"]
    #[inline(always)]
    pub const fn data_2(&self) -> &Data2 {
        &self.data_2
    }
    #[doc = "0x4c - Data register 3"]
    #[inline(always)]
    pub const fn data_3(&self) -> &Data3 {
        &self.data_3
    }
    #[doc = "0x50 - Data register 4"]
    #[inline(always)]
    pub const fn data_4(&self) -> &Data4 {
        &self.data_4
    }
    #[doc = "0x54 - Data register 5"]
    #[inline(always)]
    pub const fn data_5(&self) -> &Data5 {
        &self.data_5
    }
    #[doc = "0x58 - Data register 6"]
    #[inline(always)]
    pub const fn data_6(&self) -> &Data6 {
        &self.data_6
    }
    #[doc = "0x5c - Data register 7"]
    #[inline(always)]
    pub const fn data_7(&self) -> &Data7 {
        &self.data_7
    }
    #[doc = "0x60 - Data register 8"]
    #[inline(always)]
    pub const fn data_8(&self) -> &Data8 {
        &self.data_8
    }
    #[doc = "0x64 - Data register 9"]
    #[inline(always)]
    pub const fn data_9(&self) -> &Data9 {
        &self.data_9
    }
    #[doc = "0x68 - Data register 10"]
    #[inline(always)]
    pub const fn data_10(&self) -> &Data10 {
        &self.data_10
    }
    #[doc = "0x6c - Data register 11"]
    #[inline(always)]
    pub const fn data_11(&self) -> &Data11 {
        &self.data_11
    }
    #[doc = "0x70 - Data register 12"]
    #[inline(always)]
    pub const fn data_12(&self) -> &Data12 {
        &self.data_12
    }
    #[doc = "0x74 - Receive Message Counter Register"]
    #[inline(always)]
    pub const fn rx_message_cnt(&self) -> &RxMessageCnt {
        &self.rx_message_cnt
    }
    #[doc = "0x7c - Clock Divider register"]
    #[inline(always)]
    pub const fn clock_divider(&self) -> &ClockDivider {
        &self.clock_divider
    }
}
#[doc = "MODE (rw) register accessor: Mode Register\n\nYou can [`read`](crate::Reg::read) this register and get [`mode::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mode::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mode`] module"]
#[doc(alias = "MODE")]
pub type Mode = crate::Reg<mode::ModeSpec>;
#[doc = "Mode Register"]
pub mod mode;
#[doc = "CMD (w) register accessor: Command Register\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cmd::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cmd`] module"]
#[doc(alias = "CMD")]
pub type Cmd = crate::Reg<cmd::CmdSpec>;
#[doc = "Command Register"]
pub mod cmd;
#[doc = "STATUS (r) register accessor: Status register\n\nYou can [`read`](crate::Reg::read) this register and get [`status::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@status`] module"]
#[doc(alias = "STATUS")]
pub type Status = crate::Reg<status::StatusSpec>;
#[doc = "Status register"]
pub mod status;
#[doc = "INT_RAW (r) register accessor: Interrupt Register\n\nYou can [`read`](crate::Reg::read) this register and get [`int_raw::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@int_raw`] module"]
#[doc(alias = "INT_RAW")]
pub type IntRaw = crate::Reg<int_raw::IntRawSpec>;
#[doc = "Interrupt Register"]
pub mod int_raw;
#[doc = "INT_ENA (rw) register accessor: Interrupt Enable Register\n\nYou can [`read`](crate::Reg::read) this register and get [`int_ena::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`int_ena::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@int_ena`] module"]
#[doc(alias = "INT_ENA")]
pub type IntEna = crate::Reg<int_ena::IntEnaSpec>;
#[doc = "Interrupt Enable Register"]
pub mod int_ena;
#[doc = "BUS_TIMING_0 (rw) register accessor: Bus Timing Register 0\n\nYou can [`read`](crate::Reg::read) this register and get [`bus_timing_0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bus_timing_0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@bus_timing_0`] module"]
#[doc(alias = "BUS_TIMING_0")]
pub type BusTiming0 = crate::Reg<bus_timing_0::BusTiming0Spec>;
#[doc = "Bus Timing Register 0"]
pub mod bus_timing_0;
#[doc = "BUS_TIMING_1 (rw) register accessor: Bus Timing Register 1\n\nYou can [`read`](crate::Reg::read) this register and get [`bus_timing_1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bus_timing_1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@bus_timing_1`] module"]
#[doc(alias = "BUS_TIMING_1")]
pub type BusTiming1 = crate::Reg<bus_timing_1::BusTiming1Spec>;
#[doc = "Bus Timing Register 1"]
pub mod bus_timing_1;
#[doc = "ARB_LOST_CAP (r) register accessor: Arbitration Lost Capture Register\n\nYou can [`read`](crate::Reg::read) this register and get [`arb_lost_cap::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@arb_lost_cap`] module"]
#[doc(alias = "ARB_LOST_CAP")]
pub type ArbLostCap = crate::Reg<arb_lost_cap::ArbLostCapSpec>;
#[doc = "Arbitration Lost Capture Register"]
pub mod arb_lost_cap;
#[doc = "ERR_CODE_CAP (r) register accessor: Error Code Capture Register\n\nYou can [`read`](crate::Reg::read) this register and get [`err_code_cap::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@err_code_cap`] module"]
#[doc(alias = "ERR_CODE_CAP")]
pub type ErrCodeCap = crate::Reg<err_code_cap::ErrCodeCapSpec>;
#[doc = "Error Code Capture Register"]
pub mod err_code_cap;
#[doc = "ERR_WARNING_LIMIT (rw) register accessor: Error Warning Limit Register\n\nYou can [`read`](crate::Reg::read) this register and get [`err_warning_limit::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`err_warning_limit::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@err_warning_limit`] module"]
#[doc(alias = "ERR_WARNING_LIMIT")]
pub type ErrWarningLimit = crate::Reg<err_warning_limit::ErrWarningLimitSpec>;
#[doc = "Error Warning Limit Register"]
pub mod err_warning_limit;
#[doc = "RX_ERR_CNT (rw) register accessor: Receive Error Counter Register\n\nYou can [`read`](crate::Reg::read) this register and get [`rx_err_cnt::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rx_err_cnt::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rx_err_cnt`] module"]
#[doc(alias = "RX_ERR_CNT")]
pub type RxErrCnt = crate::Reg<rx_err_cnt::RxErrCntSpec>;
#[doc = "Receive Error Counter Register"]
pub mod rx_err_cnt;
#[doc = "TX_ERR_CNT (rw) register accessor: Transmit Error Counter Register\n\nYou can [`read`](crate::Reg::read) this register and get [`tx_err_cnt::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tx_err_cnt::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tx_err_cnt`] module"]
#[doc(alias = "TX_ERR_CNT")]
pub type TxErrCnt = crate::Reg<tx_err_cnt::TxErrCntSpec>;
#[doc = "Transmit Error Counter Register"]
pub mod tx_err_cnt;
#[doc = "DATA_0 (rw) register accessor: Data register 0\n\nYou can [`read`](crate::Reg::read) this register and get [`data_0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`data_0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@data_0`] module"]
#[doc(alias = "DATA_0")]
pub type Data0 = crate::Reg<data_0::Data0Spec>;
#[doc = "Data register 0"]
pub mod data_0;
#[doc = "DATA_1 (rw) register accessor: Data register 1\n\nYou can [`read`](crate::Reg::read) this register and get [`data_1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`data_1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@data_1`] module"]
#[doc(alias = "DATA_1")]
pub type Data1 = crate::Reg<data_1::Data1Spec>;
#[doc = "Data register 1"]
pub mod data_1;
#[doc = "DATA_2 (rw) register accessor: Data register 2\n\nYou can [`read`](crate::Reg::read) this register and get [`data_2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`data_2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@data_2`] module"]
#[doc(alias = "DATA_2")]
pub type Data2 = crate::Reg<data_2::Data2Spec>;
#[doc = "Data register 2"]
pub mod data_2;
#[doc = "DATA_3 (rw) register accessor: Data register 3\n\nYou can [`read`](crate::Reg::read) this register and get [`data_3::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`data_3::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@data_3`] module"]
#[doc(alias = "DATA_3")]
pub type Data3 = crate::Reg<data_3::Data3Spec>;
#[doc = "Data register 3"]
pub mod data_3;
#[doc = "DATA_4 (rw) register accessor: Data register 4\n\nYou can [`read`](crate::Reg::read) this register and get [`data_4::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`data_4::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@data_4`] module"]
#[doc(alias = "DATA_4")]
pub type Data4 = crate::Reg<data_4::Data4Spec>;
#[doc = "Data register 4"]
pub mod data_4;
#[doc = "DATA_5 (rw) register accessor: Data register 5\n\nYou can [`read`](crate::Reg::read) this register and get [`data_5::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`data_5::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@data_5`] module"]
#[doc(alias = "DATA_5")]
pub type Data5 = crate::Reg<data_5::Data5Spec>;
#[doc = "Data register 5"]
pub mod data_5;
#[doc = "DATA_6 (rw) register accessor: Data register 6\n\nYou can [`read`](crate::Reg::read) this register and get [`data_6::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`data_6::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@data_6`] module"]
#[doc(alias = "DATA_6")]
pub type Data6 = crate::Reg<data_6::Data6Spec>;
#[doc = "Data register 6"]
pub mod data_6;
#[doc = "DATA_7 (rw) register accessor: Data register 7\n\nYou can [`read`](crate::Reg::read) this register and get [`data_7::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`data_7::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@data_7`] module"]
#[doc(alias = "DATA_7")]
pub type Data7 = crate::Reg<data_7::Data7Spec>;
#[doc = "Data register 7"]
pub mod data_7;
#[doc = "DATA_8 (rw) register accessor: Data register 8\n\nYou can [`read`](crate::Reg::read) this register and get [`data_8::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`data_8::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@data_8`] module"]
#[doc(alias = "DATA_8")]
pub type Data8 = crate::Reg<data_8::Data8Spec>;
#[doc = "Data register 8"]
pub mod data_8;
#[doc = "DATA_9 (rw) register accessor: Data register 9\n\nYou can [`read`](crate::Reg::read) this register and get [`data_9::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`data_9::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@data_9`] module"]
#[doc(alias = "DATA_9")]
pub type Data9 = crate::Reg<data_9::Data9Spec>;
#[doc = "Data register 9"]
pub mod data_9;
#[doc = "DATA_10 (rw) register accessor: Data register 10\n\nYou can [`read`](crate::Reg::read) this register and get [`data_10::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`data_10::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@data_10`] module"]
#[doc(alias = "DATA_10")]
pub type Data10 = crate::Reg<data_10::Data10Spec>;
#[doc = "Data register 10"]
pub mod data_10;
#[doc = "DATA_11 (rw) register accessor: Data register 11\n\nYou can [`read`](crate::Reg::read) this register and get [`data_11::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`data_11::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@data_11`] module"]
#[doc(alias = "DATA_11")]
pub type Data11 = crate::Reg<data_11::Data11Spec>;
#[doc = "Data register 11"]
pub mod data_11;
#[doc = "DATA_12 (rw) register accessor: Data register 12\n\nYou can [`read`](crate::Reg::read) this register and get [`data_12::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`data_12::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@data_12`] module"]
#[doc(alias = "DATA_12")]
pub type Data12 = crate::Reg<data_12::Data12Spec>;
#[doc = "Data register 12"]
pub mod data_12;
#[doc = "RX_MESSAGE_CNT (r) register accessor: Receive Message Counter Register\n\nYou can [`read`](crate::Reg::read) this register and get [`rx_message_cnt::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rx_message_cnt`] module"]
#[doc(alias = "RX_MESSAGE_CNT")]
pub type RxMessageCnt = crate::Reg<rx_message_cnt::RxMessageCntSpec>;
#[doc = "Receive Message Counter Register"]
pub mod rx_message_cnt;
#[doc = "CLOCK_DIVIDER (rw) register accessor: Clock Divider register\n\nYou can [`read`](crate::Reg::read) this register and get [`clock_divider::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`clock_divider::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@clock_divider`] module"]
#[doc(alias = "CLOCK_DIVIDER")]
pub type ClockDivider = crate::Reg<clock_divider::ClockDividerSpec>;
#[doc = "Clock Divider register"]
pub mod clock_divider;
