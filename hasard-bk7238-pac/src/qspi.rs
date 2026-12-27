#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    sw_cmd: SwCmd,
    sw_addr: SwAddr,
    sw_dum: SwDum,
    sw_dat: SwDat,
    addr_vid_ini: AddrVidIni,
    _reserved5: [u8; 0x10],
    sw_op: SwOp,
    _reserved6: [u8; 0x08],
    ge0_data: Ge0Data,
    ge1_data: Ge1Data,
    _reserved8: [u8; 0x10],
    ge0_th: Ge0Th,
    ge1_th: Ge1Th,
    _reserved10: [u8; 0x0c],
    ge0_dep: Ge0Dep,
    ge1_dep: Ge1Dep,
    _reserved12: [u8; 0x04],
    enable: Enable,
    _reserved13: [u8; 0x04],
    qspi_ctrl: QspiCtrl,
    _reserved14: [u8; 0x1c],
    qspi_dcache_rd_cmd: QspiDcacheRdCmd,
    qspi_dcache_rd_addr: QspiDcacheRdAddr,
    qspi_dcache_rd_dum: QspiDcacheRdDum,
    qspi_dcache_rd_dat: QspiDcacheRdDat,
    qspi_dcache_wr_cmd: QspiDcacheWrCmd,
    qspi_dcache_wr_addr: QspiDcacheWrAddr,
    qspi_dcache_wr_dum: QspiDcacheWrDum,
    qspi_dcache_wr_dat: QspiDcacheWrDat,
    qspi_dcache_request: QspiDcacheRequest,
    _reserved23: [u8; 0x20],
    fifo_status: FifoStatus,
    int_status: IntStatus,
}
impl RegisterBlock {
    #[doc = "0x00 - sw_cmd register"]
    #[inline(always)]
    pub const fn sw_cmd(&self) -> &SwCmd {
        &self.sw_cmd
    }
    #[doc = "0x04 - sw_addr register"]
    #[inline(always)]
    pub const fn sw_addr(&self) -> &SwAddr {
        &self.sw_addr
    }
    #[doc = "0x08 - sw_dum register"]
    #[inline(always)]
    pub const fn sw_dum(&self) -> &SwDum {
        &self.sw_dum
    }
    #[doc = "0x0c - sw_dat register"]
    #[inline(always)]
    pub const fn sw_dat(&self) -> &SwDat {
        &self.sw_dat
    }
    #[doc = "0x10 - addr_vid_ini register"]
    #[inline(always)]
    pub const fn addr_vid_ini(&self) -> &AddrVidIni {
        &self.addr_vid_ini
    }
    #[doc = "0x24 - sw_op register"]
    #[inline(always)]
    pub const fn sw_op(&self) -> &SwOp {
        &self.sw_op
    }
    #[doc = "0x30 - ge0_data register"]
    #[inline(always)]
    pub const fn ge0_data(&self) -> &Ge0Data {
        &self.ge0_data
    }
    #[doc = "0x34 - ge1_data register"]
    #[inline(always)]
    pub const fn ge1_data(&self) -> &Ge1Data {
        &self.ge1_data
    }
    #[doc = "0x48 - ge0_th register"]
    #[inline(always)]
    pub const fn ge0_th(&self) -> &Ge0Th {
        &self.ge0_th
    }
    #[doc = "0x4c - ge1_th register"]
    #[inline(always)]
    pub const fn ge1_th(&self) -> &Ge1Th {
        &self.ge1_th
    }
    #[doc = "0x5c - ge0_dep register"]
    #[inline(always)]
    pub const fn ge0_dep(&self) -> &Ge0Dep {
        &self.ge0_dep
    }
    #[doc = "0x60 - ge1_dep register"]
    #[inline(always)]
    pub const fn ge1_dep(&self) -> &Ge1Dep {
        &self.ge1_dep
    }
    #[doc = "0x68 - enable register"]
    #[inline(always)]
    pub const fn enable(&self) -> &Enable {
        &self.enable
    }
    #[doc = "0x70 - qspi_ctrl register"]
    #[inline(always)]
    pub const fn qspi_ctrl(&self) -> &QspiCtrl {
        &self.qspi_ctrl
    }
    #[doc = "0x90 - qspi_dcache_rd_cmd register"]
    #[inline(always)]
    pub const fn qspi_dcache_rd_cmd(&self) -> &QspiDcacheRdCmd {
        &self.qspi_dcache_rd_cmd
    }
    #[doc = "0x94 - qspi_dcache_rd_addr register"]
    #[inline(always)]
    pub const fn qspi_dcache_rd_addr(&self) -> &QspiDcacheRdAddr {
        &self.qspi_dcache_rd_addr
    }
    #[doc = "0x98 - qspi_dcache_rd_dum register"]
    #[inline(always)]
    pub const fn qspi_dcache_rd_dum(&self) -> &QspiDcacheRdDum {
        &self.qspi_dcache_rd_dum
    }
    #[doc = "0x9c - qspi_dcache_rd_dat register"]
    #[inline(always)]
    pub const fn qspi_dcache_rd_dat(&self) -> &QspiDcacheRdDat {
        &self.qspi_dcache_rd_dat
    }
    #[doc = "0xa0 - qspi_dcache_wr_cmd register"]
    #[inline(always)]
    pub const fn qspi_dcache_wr_cmd(&self) -> &QspiDcacheWrCmd {
        &self.qspi_dcache_wr_cmd
    }
    #[doc = "0xa4 - qspi_dcache_wr_addr register"]
    #[inline(always)]
    pub const fn qspi_dcache_wr_addr(&self) -> &QspiDcacheWrAddr {
        &self.qspi_dcache_wr_addr
    }
    #[doc = "0xa8 - qspi_dcache_wr_dum register"]
    #[inline(always)]
    pub const fn qspi_dcache_wr_dum(&self) -> &QspiDcacheWrDum {
        &self.qspi_dcache_wr_dum
    }
    #[doc = "0xac - qspi_dcache_wr_dat register"]
    #[inline(always)]
    pub const fn qspi_dcache_wr_dat(&self) -> &QspiDcacheWrDat {
        &self.qspi_dcache_wr_dat
    }
    #[doc = "0xb0 - qspi_dcache_request register"]
    #[inline(always)]
    pub const fn qspi_dcache_request(&self) -> &QspiDcacheRequest {
        &self.qspi_dcache_request
    }
    #[doc = "0xd4 - fifo_status register"]
    #[inline(always)]
    pub const fn fifo_status(&self) -> &FifoStatus {
        &self.fifo_status
    }
    #[doc = "0xd8 - int_status register"]
    #[inline(always)]
    pub const fn int_status(&self) -> &IntStatus {
        &self.int_status
    }
}
#[doc = "sw_cmd (rw) register accessor: sw_cmd register\n\nYou can [`read`](crate::Reg::read) this register and get [`sw_cmd::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`sw_cmd::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@sw_cmd`] module"]
#[doc(alias = "sw_cmd")]
pub type SwCmd = crate::Reg<sw_cmd::SwCmdSpec>;
#[doc = "sw_cmd register"]
pub mod sw_cmd;
#[doc = "sw_addr (rw) register accessor: sw_addr register\n\nYou can [`read`](crate::Reg::read) this register and get [`sw_addr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`sw_addr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@sw_addr`] module"]
#[doc(alias = "sw_addr")]
pub type SwAddr = crate::Reg<sw_addr::SwAddrSpec>;
#[doc = "sw_addr register"]
pub mod sw_addr;
#[doc = "sw_dum (rw) register accessor: sw_dum register\n\nYou can [`read`](crate::Reg::read) this register and get [`sw_dum::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`sw_dum::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@sw_dum`] module"]
#[doc(alias = "sw_dum")]
pub type SwDum = crate::Reg<sw_dum::SwDumSpec>;
#[doc = "sw_dum register"]
pub mod sw_dum;
#[doc = "sw_dat (rw) register accessor: sw_dat register\n\nYou can [`read`](crate::Reg::read) this register and get [`sw_dat::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`sw_dat::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@sw_dat`] module"]
#[doc(alias = "sw_dat")]
pub type SwDat = crate::Reg<sw_dat::SwDatSpec>;
#[doc = "sw_dat register"]
pub mod sw_dat;
#[doc = "addr_vid_ini (rw) register accessor: addr_vid_ini register\n\nYou can [`read`](crate::Reg::read) this register and get [`addr_vid_ini::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`addr_vid_ini::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@addr_vid_ini`] module"]
#[doc(alias = "addr_vid_ini")]
pub type AddrVidIni = crate::Reg<addr_vid_ini::AddrVidIniSpec>;
#[doc = "addr_vid_ini register"]
pub mod addr_vid_ini;
#[doc = "sw_op (rw) register accessor: sw_op register\n\nYou can [`read`](crate::Reg::read) this register and get [`sw_op::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`sw_op::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@sw_op`] module"]
#[doc(alias = "sw_op")]
pub type SwOp = crate::Reg<sw_op::SwOpSpec>;
#[doc = "sw_op register"]
pub mod sw_op;
#[doc = "ge0_data (rw) register accessor: ge0_data register\n\nYou can [`read`](crate::Reg::read) this register and get [`ge0_data::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ge0_data::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ge0_data`] module"]
#[doc(alias = "ge0_data")]
pub type Ge0Data = crate::Reg<ge0_data::Ge0DataSpec>;
#[doc = "ge0_data register"]
pub mod ge0_data;
#[doc = "ge1_data (rw) register accessor: ge1_data register\n\nYou can [`read`](crate::Reg::read) this register and get [`ge1_data::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ge1_data::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ge1_data`] module"]
#[doc(alias = "ge1_data")]
pub type Ge1Data = crate::Reg<ge1_data::Ge1DataSpec>;
#[doc = "ge1_data register"]
pub mod ge1_data;
#[doc = "ge0_th (rw) register accessor: ge0_th register\n\nYou can [`read`](crate::Reg::read) this register and get [`ge0_th::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ge0_th::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ge0_th`] module"]
#[doc(alias = "ge0_th")]
pub type Ge0Th = crate::Reg<ge0_th::Ge0ThSpec>;
#[doc = "ge0_th register"]
pub mod ge0_th;
#[doc = "ge1_th (rw) register accessor: ge1_th register\n\nYou can [`read`](crate::Reg::read) this register and get [`ge1_th::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ge1_th::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ge1_th`] module"]
#[doc(alias = "ge1_th")]
pub type Ge1Th = crate::Reg<ge1_th::Ge1ThSpec>;
#[doc = "ge1_th register"]
pub mod ge1_th;
#[doc = "ge0_dep (rw) register accessor: ge0_dep register\n\nYou can [`read`](crate::Reg::read) this register and get [`ge0_dep::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ge0_dep::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ge0_dep`] module"]
#[doc(alias = "ge0_dep")]
pub type Ge0Dep = crate::Reg<ge0_dep::Ge0DepSpec>;
#[doc = "ge0_dep register"]
pub mod ge0_dep;
#[doc = "ge1_dep (rw) register accessor: ge1_dep register\n\nYou can [`read`](crate::Reg::read) this register and get [`ge1_dep::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ge1_dep::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ge1_dep`] module"]
#[doc(alias = "ge1_dep")]
pub type Ge1Dep = crate::Reg<ge1_dep::Ge1DepSpec>;
#[doc = "ge1_dep register"]
pub mod ge1_dep;
#[doc = "enable (rw) register accessor: enable register\n\nYou can [`read`](crate::Reg::read) this register and get [`enable::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`enable::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@enable`] module"]
#[doc(alias = "enable")]
pub type Enable = crate::Reg<enable::EnableSpec>;
#[doc = "enable register"]
pub mod enable;
#[doc = "qspi_ctrl (rw) register accessor: qspi_ctrl register\n\nYou can [`read`](crate::Reg::read) this register and get [`qspi_ctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`qspi_ctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@qspi_ctrl`] module"]
#[doc(alias = "qspi_ctrl")]
pub type QspiCtrl = crate::Reg<qspi_ctrl::QspiCtrlSpec>;
#[doc = "qspi_ctrl register"]
pub mod qspi_ctrl;
#[doc = "qspi_dcache_rd_cmd (rw) register accessor: qspi_dcache_rd_cmd register\n\nYou can [`read`](crate::Reg::read) this register and get [`qspi_dcache_rd_cmd::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`qspi_dcache_rd_cmd::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@qspi_dcache_rd_cmd`] module"]
#[doc(alias = "qspi_dcache_rd_cmd")]
pub type QspiDcacheRdCmd = crate::Reg<qspi_dcache_rd_cmd::QspiDcacheRdCmdSpec>;
#[doc = "qspi_dcache_rd_cmd register"]
pub mod qspi_dcache_rd_cmd;
#[doc = "qspi_dcache_rd_addr (rw) register accessor: qspi_dcache_rd_addr register\n\nYou can [`read`](crate::Reg::read) this register and get [`qspi_dcache_rd_addr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`qspi_dcache_rd_addr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@qspi_dcache_rd_addr`] module"]
#[doc(alias = "qspi_dcache_rd_addr")]
pub type QspiDcacheRdAddr = crate::Reg<qspi_dcache_rd_addr::QspiDcacheRdAddrSpec>;
#[doc = "qspi_dcache_rd_addr register"]
pub mod qspi_dcache_rd_addr;
#[doc = "qspi_dcache_rd_dum (rw) register accessor: qspi_dcache_rd_dum register\n\nYou can [`read`](crate::Reg::read) this register and get [`qspi_dcache_rd_dum::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`qspi_dcache_rd_dum::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@qspi_dcache_rd_dum`] module"]
#[doc(alias = "qspi_dcache_rd_dum")]
pub type QspiDcacheRdDum = crate::Reg<qspi_dcache_rd_dum::QspiDcacheRdDumSpec>;
#[doc = "qspi_dcache_rd_dum register"]
pub mod qspi_dcache_rd_dum;
#[doc = "qspi_dcache_rd_dat (rw) register accessor: qspi_dcache_rd_dat register\n\nYou can [`read`](crate::Reg::read) this register and get [`qspi_dcache_rd_dat::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`qspi_dcache_rd_dat::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@qspi_dcache_rd_dat`] module"]
#[doc(alias = "qspi_dcache_rd_dat")]
pub type QspiDcacheRdDat = crate::Reg<qspi_dcache_rd_dat::QspiDcacheRdDatSpec>;
#[doc = "qspi_dcache_rd_dat register"]
pub mod qspi_dcache_rd_dat;
#[doc = "qspi_dcache_wr_cmd (rw) register accessor: qspi_dcache_wr_cmd register\n\nYou can [`read`](crate::Reg::read) this register and get [`qspi_dcache_wr_cmd::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`qspi_dcache_wr_cmd::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@qspi_dcache_wr_cmd`] module"]
#[doc(alias = "qspi_dcache_wr_cmd")]
pub type QspiDcacheWrCmd = crate::Reg<qspi_dcache_wr_cmd::QspiDcacheWrCmdSpec>;
#[doc = "qspi_dcache_wr_cmd register"]
pub mod qspi_dcache_wr_cmd;
#[doc = "qspi_dcache_wr_addr (rw) register accessor: qspi_dcache_wr_addr register\n\nYou can [`read`](crate::Reg::read) this register and get [`qspi_dcache_wr_addr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`qspi_dcache_wr_addr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@qspi_dcache_wr_addr`] module"]
#[doc(alias = "qspi_dcache_wr_addr")]
pub type QspiDcacheWrAddr = crate::Reg<qspi_dcache_wr_addr::QspiDcacheWrAddrSpec>;
#[doc = "qspi_dcache_wr_addr register"]
pub mod qspi_dcache_wr_addr;
#[doc = "qspi_dcache_wr_dum (rw) register accessor: qspi_dcache_wr_dum register\n\nYou can [`read`](crate::Reg::read) this register and get [`qspi_dcache_wr_dum::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`qspi_dcache_wr_dum::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@qspi_dcache_wr_dum`] module"]
#[doc(alias = "qspi_dcache_wr_dum")]
pub type QspiDcacheWrDum = crate::Reg<qspi_dcache_wr_dum::QspiDcacheWrDumSpec>;
#[doc = "qspi_dcache_wr_dum register"]
pub mod qspi_dcache_wr_dum;
#[doc = "qspi_dcache_wr_dat (rw) register accessor: qspi_dcache_wr_dat register\n\nYou can [`read`](crate::Reg::read) this register and get [`qspi_dcache_wr_dat::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`qspi_dcache_wr_dat::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@qspi_dcache_wr_dat`] module"]
#[doc(alias = "qspi_dcache_wr_dat")]
pub type QspiDcacheWrDat = crate::Reg<qspi_dcache_wr_dat::QspiDcacheWrDatSpec>;
#[doc = "qspi_dcache_wr_dat register"]
pub mod qspi_dcache_wr_dat;
#[doc = "qspi_dcache_request (rw) register accessor: qspi_dcache_request register\n\nYou can [`read`](crate::Reg::read) this register and get [`qspi_dcache_request::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`qspi_dcache_request::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@qspi_dcache_request`] module"]
#[doc(alias = "qspi_dcache_request")]
pub type QspiDcacheRequest = crate::Reg<qspi_dcache_request::QspiDcacheRequestSpec>;
#[doc = "qspi_dcache_request register"]
pub mod qspi_dcache_request;
#[doc = "fifo_status (rw) register accessor: fifo_status register\n\nYou can [`read`](crate::Reg::read) this register and get [`fifo_status::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`fifo_status::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@fifo_status`] module"]
#[doc(alias = "fifo_status")]
pub type FifoStatus = crate::Reg<fifo_status::FifoStatusSpec>;
#[doc = "fifo_status register"]
pub mod fifo_status;
#[doc = "int_status (rw) register accessor: int_status register\n\nYou can [`read`](crate::Reg::read) this register and get [`int_status::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`int_status::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@int_status`] module"]
#[doc(alias = "int_status")]
pub type IntStatus = crate::Reg<int_status::IntStatusSpec>;
#[doc = "int_status register"]
pub mod int_status;
