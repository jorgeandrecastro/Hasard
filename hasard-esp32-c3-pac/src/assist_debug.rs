#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    core_0_montr_ena: Core0MontrEna,
    core_0_intr_raw: Core0IntrRaw,
    core_0_intr_ena: Core0IntrEna,
    core_0_intr_clr: Core0IntrClr,
    core_0_area_dram0_0_min: Core0AreaDram0_0Min,
    core_0_area_dram0_0_max: Core0AreaDram0_0Max,
    core_0_area_dram0_1_min: Core0AreaDram0_1Min,
    core_0_area_dram0_1_max: Core0AreaDram0_1Max,
    core_0_area_pif_0_min: Core0AreaPif0Min,
    core_0_area_pif_0_max: Core0AreaPif0Max,
    core_0_area_pif_1_min: Core0AreaPif1Min,
    core_0_area_pif_1_max: Core0AreaPif1Max,
    core_0_area_pc: Core0AreaPc,
    core_0_area_sp: Core0AreaSp,
    core_0_sp_min: Core0SpMin,
    core_0_sp_max: Core0SpMax,
    core_0_sp_pc: Core0SpPc,
    core_0_rcd_en: Core0RcdEn,
    core_0_rcd_pdebugpc: Core0RcdPdebugpc,
    core_0_rcd_pdebugsp: Core0RcdPdebugsp,
    core_0_iram0_exception_monitor_0: Core0Iram0ExceptionMonitor0,
    core_0_iram0_exception_monitor_1: Core0Iram0ExceptionMonitor1,
    core_0_dram0_exception_monitor_0: Core0Dram0ExceptionMonitor0,
    core_0_dram0_exception_monitor_1: Core0Dram0ExceptionMonitor1,
    core_0_dram0_exception_monitor_2: Core0Dram0ExceptionMonitor2,
    core_0_dram0_exception_monitor_3: Core0Dram0ExceptionMonitor3,
    core_x_iram0_dram0_exception_monitor_0: CoreXIram0Dram0ExceptionMonitor0,
    core_x_iram0_dram0_exception_monitor_1: CoreXIram0Dram0ExceptionMonitor1,
    log_setting: LogSetting,
    log_data_0: LogData0,
    log_data_mask: LogDataMask,
    log_min: LogMin,
    log_max: LogMax,
    log_mem_start: LogMemStart,
    log_mem_end: LogMemEnd,
    log_mem_writing_addr: LogMemWritingAddr,
    log_mem_full_flag: LogMemFullFlag,
    c0re_0_lastpc_before_exception: C0re0LastpcBeforeException,
    c0re_0_debug_mode: C0re0DebugMode,
    _reserved39: [u8; 0x0160],
    date: Date,
}
impl RegisterBlock {
    #[doc = "0x00 - ASSIST_DEBUG_C0RE_0_MONTR_ENA_REG"]
    #[inline(always)]
    pub const fn core_0_montr_ena(&self) -> &Core0MontrEna {
        &self.core_0_montr_ena
    }
    #[doc = "0x04 - ASSIST_DEBUG_CORE_0_INTR_RAW_REG"]
    #[inline(always)]
    pub const fn core_0_intr_raw(&self) -> &Core0IntrRaw {
        &self.core_0_intr_raw
    }
    #[doc = "0x08 - ASSIST_DEBUG_CORE_0_INTR_ENA_REG"]
    #[inline(always)]
    pub const fn core_0_intr_ena(&self) -> &Core0IntrEna {
        &self.core_0_intr_ena
    }
    #[doc = "0x0c - ASSIST_DEBUG_CORE_0_INTR_CLR_REG"]
    #[inline(always)]
    pub const fn core_0_intr_clr(&self) -> &Core0IntrClr {
        &self.core_0_intr_clr
    }
    #[doc = "0x10 - ASSIST_DEBUG_CORE_0_AREA_DRAM0_0_MIN_REG"]
    #[inline(always)]
    pub const fn core_0_area_dram0_0_min(&self) -> &Core0AreaDram0_0Min {
        &self.core_0_area_dram0_0_min
    }
    #[doc = "0x14 - ASSIST_DEBUG_CORE_0_AREA_DRAM0_0_MAX_REG"]
    #[inline(always)]
    pub const fn core_0_area_dram0_0_max(&self) -> &Core0AreaDram0_0Max {
        &self.core_0_area_dram0_0_max
    }
    #[doc = "0x18 - ASSIST_DEBUG_CORE_0_AREA_DRAM0_1_MIN_REG"]
    #[inline(always)]
    pub const fn core_0_area_dram0_1_min(&self) -> &Core0AreaDram0_1Min {
        &self.core_0_area_dram0_1_min
    }
    #[doc = "0x1c - ASSIST_DEBUG_CORE_0_AREA_DRAM0_1_MAX_REG"]
    #[inline(always)]
    pub const fn core_0_area_dram0_1_max(&self) -> &Core0AreaDram0_1Max {
        &self.core_0_area_dram0_1_max
    }
    #[doc = "0x20 - ASSIST_DEBUG_CORE_0_AREA_PIF_0_MIN_REG"]
    #[inline(always)]
    pub const fn core_0_area_pif_0_min(&self) -> &Core0AreaPif0Min {
        &self.core_0_area_pif_0_min
    }
    #[doc = "0x24 - ASSIST_DEBUG_CORE_0_AREA_PIF_0_MAX_REG"]
    #[inline(always)]
    pub const fn core_0_area_pif_0_max(&self) -> &Core0AreaPif0Max {
        &self.core_0_area_pif_0_max
    }
    #[doc = "0x28 - ASSIST_DEBUG_CORE_0_AREA_PIF_1_MIN_REG"]
    #[inline(always)]
    pub const fn core_0_area_pif_1_min(&self) -> &Core0AreaPif1Min {
        &self.core_0_area_pif_1_min
    }
    #[doc = "0x2c - ASSIST_DEBUG_CORE_0_AREA_PIF_1_MAX_REG"]
    #[inline(always)]
    pub const fn core_0_area_pif_1_max(&self) -> &Core0AreaPif1Max {
        &self.core_0_area_pif_1_max
    }
    #[doc = "0x30 - ASSIST_DEBUG_CORE_0_AREA_PC_REG"]
    #[inline(always)]
    pub const fn core_0_area_pc(&self) -> &Core0AreaPc {
        &self.core_0_area_pc
    }
    #[doc = "0x34 - ASSIST_DEBUG_CORE_0_AREA_SP_REG"]
    #[inline(always)]
    pub const fn core_0_area_sp(&self) -> &Core0AreaSp {
        &self.core_0_area_sp
    }
    #[doc = "0x38 - ASSIST_DEBUG_CORE_0_SP_MIN_REG"]
    #[inline(always)]
    pub const fn core_0_sp_min(&self) -> &Core0SpMin {
        &self.core_0_sp_min
    }
    #[doc = "0x3c - ASSIST_DEBUG_CORE_0_SP_MAX_REG"]
    #[inline(always)]
    pub const fn core_0_sp_max(&self) -> &Core0SpMax {
        &self.core_0_sp_max
    }
    #[doc = "0x40 - ASSIST_DEBUG_CORE_0_SP_PC_REG"]
    #[inline(always)]
    pub const fn core_0_sp_pc(&self) -> &Core0SpPc {
        &self.core_0_sp_pc
    }
    #[doc = "0x44 - ASSIST_DEBUG_CORE_0_RCD_EN_REG"]
    #[inline(always)]
    pub const fn core_0_rcd_en(&self) -> &Core0RcdEn {
        &self.core_0_rcd_en
    }
    #[doc = "0x48 - ASSIST_DEBUG_CORE_0_RCD_PDEBUGPC_REG"]
    #[inline(always)]
    pub const fn core_0_rcd_pdebugpc(&self) -> &Core0RcdPdebugpc {
        &self.core_0_rcd_pdebugpc
    }
    #[doc = "0x4c - ASSIST_DEBUG_CORE_0_RCD_PDEBUGSP_REG"]
    #[inline(always)]
    pub const fn core_0_rcd_pdebugsp(&self) -> &Core0RcdPdebugsp {
        &self.core_0_rcd_pdebugsp
    }
    #[doc = "0x50 - ASSIST_DEBUG_CORE_0_RCD_PDEBUGSP_REG"]
    #[inline(always)]
    pub const fn core_0_iram0_exception_monitor_0(&self) -> &Core0Iram0ExceptionMonitor0 {
        &self.core_0_iram0_exception_monitor_0
    }
    #[doc = "0x54 - ASSIST_DEBUG_CORE_0_IRAM0_EXCEPTION_MONITOR_1_REG"]
    #[inline(always)]
    pub const fn core_0_iram0_exception_monitor_1(&self) -> &Core0Iram0ExceptionMonitor1 {
        &self.core_0_iram0_exception_monitor_1
    }
    #[doc = "0x58 - ASSIST_DEBUG_CORE_0_DRAM0_EXCEPTION_MONITOR_0_REG"]
    #[inline(always)]
    pub const fn core_0_dram0_exception_monitor_0(&self) -> &Core0Dram0ExceptionMonitor0 {
        &self.core_0_dram0_exception_monitor_0
    }
    #[doc = "0x5c - ASSIST_DEBUG_CORE_0_DRAM0_EXCEPTION_MONITOR_1_REG"]
    #[inline(always)]
    pub const fn core_0_dram0_exception_monitor_1(&self) -> &Core0Dram0ExceptionMonitor1 {
        &self.core_0_dram0_exception_monitor_1
    }
    #[doc = "0x60 - ASSIST_DEBUG_CORE_0_DRAM0_EXCEPTION_MONITOR_1_REG"]
    #[inline(always)]
    pub const fn core_0_dram0_exception_monitor_2(&self) -> &Core0Dram0ExceptionMonitor2 {
        &self.core_0_dram0_exception_monitor_2
    }
    #[doc = "0x64 - ASSIST_DEBUG_CORE_0_DRAM0_EXCEPTION_MONITOR_3_REG"]
    #[inline(always)]
    pub const fn core_0_dram0_exception_monitor_3(&self) -> &Core0Dram0ExceptionMonitor3 {
        &self.core_0_dram0_exception_monitor_3
    }
    #[doc = "0x68 - ASSIST_DEBUG_CORE_X_IRAM0_DRAM0_EXCEPTION_MONITOR_0_REG"]
    #[inline(always)]
    pub const fn core_x_iram0_dram0_exception_monitor_0(&self) -> &CoreXIram0Dram0ExceptionMonitor0 {
        &self.core_x_iram0_dram0_exception_monitor_0
    }
    #[doc = "0x6c - ASSIST_DEBUG_CORE_X_IRAM0_DRAM0_EXCEPTION_MONITOR_1_REG"]
    #[inline(always)]
    pub const fn core_x_iram0_dram0_exception_monitor_1(&self) -> &CoreXIram0Dram0ExceptionMonitor1 {
        &self.core_x_iram0_dram0_exception_monitor_1
    }
    #[doc = "0x70 - ASSIST_DEBUG_LOG_SETTING"]
    #[inline(always)]
    pub const fn log_setting(&self) -> &LogSetting {
        &self.log_setting
    }
    #[doc = "0x74 - ASSIST_DEBUG_LOG_DATA_0_REG"]
    #[inline(always)]
    pub const fn log_data_0(&self) -> &LogData0 {
        &self.log_data_0
    }
    #[doc = "0x78 - ASSIST_DEBUG_LOG_DATA_MASK_REG"]
    #[inline(always)]
    pub const fn log_data_mask(&self) -> &LogDataMask {
        &self.log_data_mask
    }
    #[doc = "0x7c - ASSIST_DEBUG_LOG_MIN_REG"]
    #[inline(always)]
    pub const fn log_min(&self) -> &LogMin {
        &self.log_min
    }
    #[doc = "0x80 - ASSIST_DEBUG_LOG_MAX_REG"]
    #[inline(always)]
    pub const fn log_max(&self) -> &LogMax {
        &self.log_max
    }
    #[doc = "0x84 - ASSIST_DEBUG_LOG_MEM_START_REG"]
    #[inline(always)]
    pub const fn log_mem_start(&self) -> &LogMemStart {
        &self.log_mem_start
    }
    #[doc = "0x88 - ASSIST_DEBUG_LOG_MEM_END_REG"]
    #[inline(always)]
    pub const fn log_mem_end(&self) -> &LogMemEnd {
        &self.log_mem_end
    }
    #[doc = "0x8c - ASSIST_DEBUG_LOG_MEM_WRITING_ADDR_REG"]
    #[inline(always)]
    pub const fn log_mem_writing_addr(&self) -> &LogMemWritingAddr {
        &self.log_mem_writing_addr
    }
    #[doc = "0x90 - ASSIST_DEBUG_LOG_MEM_FULL_FLAG_REG"]
    #[inline(always)]
    pub const fn log_mem_full_flag(&self) -> &LogMemFullFlag {
        &self.log_mem_full_flag
    }
    #[doc = "0x94 - ASSIST_DEBUG_C0RE_0_LASTPC_BEFORE_EXCEPTION"]
    #[inline(always)]
    pub const fn c0re_0_lastpc_before_exception(&self) -> &C0re0LastpcBeforeException {
        &self.c0re_0_lastpc_before_exception
    }
    #[doc = "0x98 - ASSIST_DEBUG_C0RE_0_DEBUG_MODE"]
    #[inline(always)]
    pub const fn c0re_0_debug_mode(&self) -> &C0re0DebugMode {
        &self.c0re_0_debug_mode
    }
    #[doc = "0x1fc - ASSIST_DEBUG_DATE_REG"]
    #[inline(always)]
    pub const fn date(&self) -> &Date {
        &self.date
    }
}
#[doc = "CORE_0_MONTR_ENA (rw) register accessor: ASSIST_DEBUG_C0RE_0_MONTR_ENA_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_0_montr_ena::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`core_0_montr_ena::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@core_0_montr_ena`] module"]
#[doc(alias = "CORE_0_MONTR_ENA")]
pub type Core0MontrEna = crate::Reg<core_0_montr_ena::Core0MontrEnaSpec>;
#[doc = "ASSIST_DEBUG_C0RE_0_MONTR_ENA_REG"]
pub mod core_0_montr_ena;
#[doc = "CORE_0_INTR_RAW (r) register accessor: ASSIST_DEBUG_CORE_0_INTR_RAW_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_0_intr_raw::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@core_0_intr_raw`] module"]
#[doc(alias = "CORE_0_INTR_RAW")]
pub type Core0IntrRaw = crate::Reg<core_0_intr_raw::Core0IntrRawSpec>;
#[doc = "ASSIST_DEBUG_CORE_0_INTR_RAW_REG"]
pub mod core_0_intr_raw;
#[doc = "CORE_0_INTR_ENA (rw) register accessor: ASSIST_DEBUG_CORE_0_INTR_ENA_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_0_intr_ena::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`core_0_intr_ena::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@core_0_intr_ena`] module"]
#[doc(alias = "CORE_0_INTR_ENA")]
pub type Core0IntrEna = crate::Reg<core_0_intr_ena::Core0IntrEnaSpec>;
#[doc = "ASSIST_DEBUG_CORE_0_INTR_ENA_REG"]
pub mod core_0_intr_ena;
#[doc = "CORE_0_INTR_CLR (rw) register accessor: ASSIST_DEBUG_CORE_0_INTR_CLR_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_0_intr_clr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`core_0_intr_clr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@core_0_intr_clr`] module"]
#[doc(alias = "CORE_0_INTR_CLR")]
pub type Core0IntrClr = crate::Reg<core_0_intr_clr::Core0IntrClrSpec>;
#[doc = "ASSIST_DEBUG_CORE_0_INTR_CLR_REG"]
pub mod core_0_intr_clr;
#[doc = "CORE_0_AREA_DRAM0_0_MIN (rw) register accessor: ASSIST_DEBUG_CORE_0_AREA_DRAM0_0_MIN_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_0_area_dram0_0_min::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`core_0_area_dram0_0_min::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@core_0_area_dram0_0_min`] module"]
#[doc(alias = "CORE_0_AREA_DRAM0_0_MIN")]
pub type Core0AreaDram0_0Min = crate::Reg<core_0_area_dram0_0_min::Core0AreaDram0_0MinSpec>;
#[doc = "ASSIST_DEBUG_CORE_0_AREA_DRAM0_0_MIN_REG"]
pub mod core_0_area_dram0_0_min;
#[doc = "CORE_0_AREA_DRAM0_0_MAX (rw) register accessor: ASSIST_DEBUG_CORE_0_AREA_DRAM0_0_MAX_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_0_area_dram0_0_max::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`core_0_area_dram0_0_max::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@core_0_area_dram0_0_max`] module"]
#[doc(alias = "CORE_0_AREA_DRAM0_0_MAX")]
pub type Core0AreaDram0_0Max = crate::Reg<core_0_area_dram0_0_max::Core0AreaDram0_0MaxSpec>;
#[doc = "ASSIST_DEBUG_CORE_0_AREA_DRAM0_0_MAX_REG"]
pub mod core_0_area_dram0_0_max;
#[doc = "CORE_0_AREA_DRAM0_1_MIN (rw) register accessor: ASSIST_DEBUG_CORE_0_AREA_DRAM0_1_MIN_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_0_area_dram0_1_min::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`core_0_area_dram0_1_min::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@core_0_area_dram0_1_min`] module"]
#[doc(alias = "CORE_0_AREA_DRAM0_1_MIN")]
pub type Core0AreaDram0_1Min = crate::Reg<core_0_area_dram0_1_min::Core0AreaDram0_1MinSpec>;
#[doc = "ASSIST_DEBUG_CORE_0_AREA_DRAM0_1_MIN_REG"]
pub mod core_0_area_dram0_1_min;
#[doc = "CORE_0_AREA_DRAM0_1_MAX (rw) register accessor: ASSIST_DEBUG_CORE_0_AREA_DRAM0_1_MAX_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_0_area_dram0_1_max::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`core_0_area_dram0_1_max::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@core_0_area_dram0_1_max`] module"]
#[doc(alias = "CORE_0_AREA_DRAM0_1_MAX")]
pub type Core0AreaDram0_1Max = crate::Reg<core_0_area_dram0_1_max::Core0AreaDram0_1MaxSpec>;
#[doc = "ASSIST_DEBUG_CORE_0_AREA_DRAM0_1_MAX_REG"]
pub mod core_0_area_dram0_1_max;
#[doc = "CORE_0_AREA_PIF_0_MIN (rw) register accessor: ASSIST_DEBUG_CORE_0_AREA_PIF_0_MIN_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_0_area_pif_0_min::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`core_0_area_pif_0_min::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@core_0_area_pif_0_min`] module"]
#[doc(alias = "CORE_0_AREA_PIF_0_MIN")]
pub type Core0AreaPif0Min = crate::Reg<core_0_area_pif_0_min::Core0AreaPif0MinSpec>;
#[doc = "ASSIST_DEBUG_CORE_0_AREA_PIF_0_MIN_REG"]
pub mod core_0_area_pif_0_min;
#[doc = "CORE_0_AREA_PIF_0_MAX (rw) register accessor: ASSIST_DEBUG_CORE_0_AREA_PIF_0_MAX_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_0_area_pif_0_max::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`core_0_area_pif_0_max::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@core_0_area_pif_0_max`] module"]
#[doc(alias = "CORE_0_AREA_PIF_0_MAX")]
pub type Core0AreaPif0Max = crate::Reg<core_0_area_pif_0_max::Core0AreaPif0MaxSpec>;
#[doc = "ASSIST_DEBUG_CORE_0_AREA_PIF_0_MAX_REG"]
pub mod core_0_area_pif_0_max;
#[doc = "CORE_0_AREA_PIF_1_MIN (rw) register accessor: ASSIST_DEBUG_CORE_0_AREA_PIF_1_MIN_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_0_area_pif_1_min::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`core_0_area_pif_1_min::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@core_0_area_pif_1_min`] module"]
#[doc(alias = "CORE_0_AREA_PIF_1_MIN")]
pub type Core0AreaPif1Min = crate::Reg<core_0_area_pif_1_min::Core0AreaPif1MinSpec>;
#[doc = "ASSIST_DEBUG_CORE_0_AREA_PIF_1_MIN_REG"]
pub mod core_0_area_pif_1_min;
#[doc = "CORE_0_AREA_PIF_1_MAX (rw) register accessor: ASSIST_DEBUG_CORE_0_AREA_PIF_1_MAX_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_0_area_pif_1_max::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`core_0_area_pif_1_max::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@core_0_area_pif_1_max`] module"]
#[doc(alias = "CORE_0_AREA_PIF_1_MAX")]
pub type Core0AreaPif1Max = crate::Reg<core_0_area_pif_1_max::Core0AreaPif1MaxSpec>;
#[doc = "ASSIST_DEBUG_CORE_0_AREA_PIF_1_MAX_REG"]
pub mod core_0_area_pif_1_max;
#[doc = "CORE_0_AREA_PC (r) register accessor: ASSIST_DEBUG_CORE_0_AREA_PC_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_0_area_pc::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@core_0_area_pc`] module"]
#[doc(alias = "CORE_0_AREA_PC")]
pub type Core0AreaPc = crate::Reg<core_0_area_pc::Core0AreaPcSpec>;
#[doc = "ASSIST_DEBUG_CORE_0_AREA_PC_REG"]
pub mod core_0_area_pc;
#[doc = "CORE_0_AREA_SP (r) register accessor: ASSIST_DEBUG_CORE_0_AREA_SP_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_0_area_sp::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@core_0_area_sp`] module"]
#[doc(alias = "CORE_0_AREA_SP")]
pub type Core0AreaSp = crate::Reg<core_0_area_sp::Core0AreaSpSpec>;
#[doc = "ASSIST_DEBUG_CORE_0_AREA_SP_REG"]
pub mod core_0_area_sp;
#[doc = "CORE_0_SP_MIN (rw) register accessor: ASSIST_DEBUG_CORE_0_SP_MIN_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_0_sp_min::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`core_0_sp_min::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@core_0_sp_min`] module"]
#[doc(alias = "CORE_0_SP_MIN")]
pub type Core0SpMin = crate::Reg<core_0_sp_min::Core0SpMinSpec>;
#[doc = "ASSIST_DEBUG_CORE_0_SP_MIN_REG"]
pub mod core_0_sp_min;
#[doc = "CORE_0_SP_MAX (rw) register accessor: ASSIST_DEBUG_CORE_0_SP_MAX_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_0_sp_max::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`core_0_sp_max::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@core_0_sp_max`] module"]
#[doc(alias = "CORE_0_SP_MAX")]
pub type Core0SpMax = crate::Reg<core_0_sp_max::Core0SpMaxSpec>;
#[doc = "ASSIST_DEBUG_CORE_0_SP_MAX_REG"]
pub mod core_0_sp_max;
#[doc = "CORE_0_SP_PC (r) register accessor: ASSIST_DEBUG_CORE_0_SP_PC_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_0_sp_pc::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@core_0_sp_pc`] module"]
#[doc(alias = "CORE_0_SP_PC")]
pub type Core0SpPc = crate::Reg<core_0_sp_pc::Core0SpPcSpec>;
#[doc = "ASSIST_DEBUG_CORE_0_SP_PC_REG"]
pub mod core_0_sp_pc;
#[doc = "CORE_0_RCD_EN (rw) register accessor: ASSIST_DEBUG_CORE_0_RCD_EN_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_0_rcd_en::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`core_0_rcd_en::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@core_0_rcd_en`] module"]
#[doc(alias = "CORE_0_RCD_EN")]
pub type Core0RcdEn = crate::Reg<core_0_rcd_en::Core0RcdEnSpec>;
#[doc = "ASSIST_DEBUG_CORE_0_RCD_EN_REG"]
pub mod core_0_rcd_en;
#[doc = "CORE_0_RCD_PDEBUGPC (r) register accessor: ASSIST_DEBUG_CORE_0_RCD_PDEBUGPC_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_0_rcd_pdebugpc::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@core_0_rcd_pdebugpc`] module"]
#[doc(alias = "CORE_0_RCD_PDEBUGPC")]
pub type Core0RcdPdebugpc = crate::Reg<core_0_rcd_pdebugpc::Core0RcdPdebugpcSpec>;
#[doc = "ASSIST_DEBUG_CORE_0_RCD_PDEBUGPC_REG"]
pub mod core_0_rcd_pdebugpc;
#[doc = "CORE_0_RCD_PDEBUGSP (r) register accessor: ASSIST_DEBUG_CORE_0_RCD_PDEBUGSP_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_0_rcd_pdebugsp::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@core_0_rcd_pdebugsp`] module"]
#[doc(alias = "CORE_0_RCD_PDEBUGSP")]
pub type Core0RcdPdebugsp = crate::Reg<core_0_rcd_pdebugsp::Core0RcdPdebugspSpec>;
#[doc = "ASSIST_DEBUG_CORE_0_RCD_PDEBUGSP_REG"]
pub mod core_0_rcd_pdebugsp;
#[doc = "CORE_0_IRAM0_EXCEPTION_MONITOR_0 (r) register accessor: ASSIST_DEBUG_CORE_0_RCD_PDEBUGSP_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_0_iram0_exception_monitor_0::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@core_0_iram0_exception_monitor_0`] module"]
#[doc(alias = "CORE_0_IRAM0_EXCEPTION_MONITOR_0")]
pub type Core0Iram0ExceptionMonitor0 = crate::Reg<core_0_iram0_exception_monitor_0::Core0Iram0ExceptionMonitor0Spec>;
#[doc = "ASSIST_DEBUG_CORE_0_RCD_PDEBUGSP_REG"]
pub mod core_0_iram0_exception_monitor_0;
#[doc = "CORE_0_IRAM0_EXCEPTION_MONITOR_1 (r) register accessor: ASSIST_DEBUG_CORE_0_IRAM0_EXCEPTION_MONITOR_1_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_0_iram0_exception_monitor_1::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@core_0_iram0_exception_monitor_1`] module"]
#[doc(alias = "CORE_0_IRAM0_EXCEPTION_MONITOR_1")]
pub type Core0Iram0ExceptionMonitor1 = crate::Reg<core_0_iram0_exception_monitor_1::Core0Iram0ExceptionMonitor1Spec>;
#[doc = "ASSIST_DEBUG_CORE_0_IRAM0_EXCEPTION_MONITOR_1_REG"]
pub mod core_0_iram0_exception_monitor_1;
#[doc = "CORE_0_DRAM0_EXCEPTION_MONITOR_0 (r) register accessor: ASSIST_DEBUG_CORE_0_DRAM0_EXCEPTION_MONITOR_0_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_0_dram0_exception_monitor_0::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@core_0_dram0_exception_monitor_0`] module"]
#[doc(alias = "CORE_0_DRAM0_EXCEPTION_MONITOR_0")]
pub type Core0Dram0ExceptionMonitor0 = crate::Reg<core_0_dram0_exception_monitor_0::Core0Dram0ExceptionMonitor0Spec>;
#[doc = "ASSIST_DEBUG_CORE_0_DRAM0_EXCEPTION_MONITOR_0_REG"]
pub mod core_0_dram0_exception_monitor_0;
#[doc = "CORE_0_DRAM0_EXCEPTION_MONITOR_1 (r) register accessor: ASSIST_DEBUG_CORE_0_DRAM0_EXCEPTION_MONITOR_1_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_0_dram0_exception_monitor_1::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@core_0_dram0_exception_monitor_1`] module"]
#[doc(alias = "CORE_0_DRAM0_EXCEPTION_MONITOR_1")]
pub type Core0Dram0ExceptionMonitor1 = crate::Reg<core_0_dram0_exception_monitor_1::Core0Dram0ExceptionMonitor1Spec>;
#[doc = "ASSIST_DEBUG_CORE_0_DRAM0_EXCEPTION_MONITOR_1_REG"]
pub mod core_0_dram0_exception_monitor_1;
#[doc = "CORE_0_DRAM0_EXCEPTION_MONITOR_2 (r) register accessor: ASSIST_DEBUG_CORE_0_DRAM0_EXCEPTION_MONITOR_1_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_0_dram0_exception_monitor_2::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@core_0_dram0_exception_monitor_2`] module"]
#[doc(alias = "CORE_0_DRAM0_EXCEPTION_MONITOR_2")]
pub type Core0Dram0ExceptionMonitor2 = crate::Reg<core_0_dram0_exception_monitor_2::Core0Dram0ExceptionMonitor2Spec>;
#[doc = "ASSIST_DEBUG_CORE_0_DRAM0_EXCEPTION_MONITOR_1_REG"]
pub mod core_0_dram0_exception_monitor_2;
#[doc = "CORE_0_DRAM0_EXCEPTION_MONITOR_3 (r) register accessor: ASSIST_DEBUG_CORE_0_DRAM0_EXCEPTION_MONITOR_3_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_0_dram0_exception_monitor_3::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@core_0_dram0_exception_monitor_3`] module"]
#[doc(alias = "CORE_0_DRAM0_EXCEPTION_MONITOR_3")]
pub type Core0Dram0ExceptionMonitor3 = crate::Reg<core_0_dram0_exception_monitor_3::Core0Dram0ExceptionMonitor3Spec>;
#[doc = "ASSIST_DEBUG_CORE_0_DRAM0_EXCEPTION_MONITOR_3_REG"]
pub mod core_0_dram0_exception_monitor_3;
#[doc = "CORE_X_IRAM0_DRAM0_EXCEPTION_MONITOR_0 (rw) register accessor: ASSIST_DEBUG_CORE_X_IRAM0_DRAM0_EXCEPTION_MONITOR_0_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_x_iram0_dram0_exception_monitor_0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`core_x_iram0_dram0_exception_monitor_0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@core_x_iram0_dram0_exception_monitor_0`] module"]
#[doc(alias = "CORE_X_IRAM0_DRAM0_EXCEPTION_MONITOR_0")]
pub type CoreXIram0Dram0ExceptionMonitor0 =
    crate::Reg<core_x_iram0_dram0_exception_monitor_0::CoreXIram0Dram0ExceptionMonitor0Spec>;
#[doc = "ASSIST_DEBUG_CORE_X_IRAM0_DRAM0_EXCEPTION_MONITOR_0_REG"]
pub mod core_x_iram0_dram0_exception_monitor_0;
#[doc = "CORE_X_IRAM0_DRAM0_EXCEPTION_MONITOR_1 (rw) register accessor: ASSIST_DEBUG_CORE_X_IRAM0_DRAM0_EXCEPTION_MONITOR_1_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_x_iram0_dram0_exception_monitor_1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`core_x_iram0_dram0_exception_monitor_1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@core_x_iram0_dram0_exception_monitor_1`] module"]
#[doc(alias = "CORE_X_IRAM0_DRAM0_EXCEPTION_MONITOR_1")]
pub type CoreXIram0Dram0ExceptionMonitor1 =
    crate::Reg<core_x_iram0_dram0_exception_monitor_1::CoreXIram0Dram0ExceptionMonitor1Spec>;
#[doc = "ASSIST_DEBUG_CORE_X_IRAM0_DRAM0_EXCEPTION_MONITOR_1_REG"]
pub mod core_x_iram0_dram0_exception_monitor_1;
#[doc = "LOG_SETTING (rw) register accessor: ASSIST_DEBUG_LOG_SETTING\n\nYou can [`read`](crate::Reg::read) this register and get [`log_setting::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`log_setting::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@log_setting`] module"]
#[doc(alias = "LOG_SETTING")]
pub type LogSetting = crate::Reg<log_setting::LogSettingSpec>;
#[doc = "ASSIST_DEBUG_LOG_SETTING"]
pub mod log_setting;
#[doc = "LOG_DATA_0 (rw) register accessor: ASSIST_DEBUG_LOG_DATA_0_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`log_data_0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`log_data_0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@log_data_0`] module"]
#[doc(alias = "LOG_DATA_0")]
pub type LogData0 = crate::Reg<log_data_0::LogData0Spec>;
#[doc = "ASSIST_DEBUG_LOG_DATA_0_REG"]
pub mod log_data_0;
#[doc = "LOG_DATA_MASK (rw) register accessor: ASSIST_DEBUG_LOG_DATA_MASK_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`log_data_mask::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`log_data_mask::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@log_data_mask`] module"]
#[doc(alias = "LOG_DATA_MASK")]
pub type LogDataMask = crate::Reg<log_data_mask::LogDataMaskSpec>;
#[doc = "ASSIST_DEBUG_LOG_DATA_MASK_REG"]
pub mod log_data_mask;
#[doc = "LOG_MIN (rw) register accessor: ASSIST_DEBUG_LOG_MIN_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`log_min::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`log_min::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@log_min`] module"]
#[doc(alias = "LOG_MIN")]
pub type LogMin = crate::Reg<log_min::LogMinSpec>;
#[doc = "ASSIST_DEBUG_LOG_MIN_REG"]
pub mod log_min;
#[doc = "LOG_MAX (rw) register accessor: ASSIST_DEBUG_LOG_MAX_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`log_max::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`log_max::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@log_max`] module"]
#[doc(alias = "LOG_MAX")]
pub type LogMax = crate::Reg<log_max::LogMaxSpec>;
#[doc = "ASSIST_DEBUG_LOG_MAX_REG"]
pub mod log_max;
#[doc = "LOG_MEM_START (rw) register accessor: ASSIST_DEBUG_LOG_MEM_START_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`log_mem_start::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`log_mem_start::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@log_mem_start`] module"]
#[doc(alias = "LOG_MEM_START")]
pub type LogMemStart = crate::Reg<log_mem_start::LogMemStartSpec>;
#[doc = "ASSIST_DEBUG_LOG_MEM_START_REG"]
pub mod log_mem_start;
#[doc = "LOG_MEM_END (rw) register accessor: ASSIST_DEBUG_LOG_MEM_END_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`log_mem_end::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`log_mem_end::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@log_mem_end`] module"]
#[doc(alias = "LOG_MEM_END")]
pub type LogMemEnd = crate::Reg<log_mem_end::LogMemEndSpec>;
#[doc = "ASSIST_DEBUG_LOG_MEM_END_REG"]
pub mod log_mem_end;
#[doc = "LOG_MEM_WRITING_ADDR (r) register accessor: ASSIST_DEBUG_LOG_MEM_WRITING_ADDR_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`log_mem_writing_addr::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@log_mem_writing_addr`] module"]
#[doc(alias = "LOG_MEM_WRITING_ADDR")]
pub type LogMemWritingAddr = crate::Reg<log_mem_writing_addr::LogMemWritingAddrSpec>;
#[doc = "ASSIST_DEBUG_LOG_MEM_WRITING_ADDR_REG"]
pub mod log_mem_writing_addr;
#[doc = "LOG_MEM_FULL_FLAG (rw) register accessor: ASSIST_DEBUG_LOG_MEM_FULL_FLAG_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`log_mem_full_flag::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`log_mem_full_flag::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@log_mem_full_flag`] module"]
#[doc(alias = "LOG_MEM_FULL_FLAG")]
pub type LogMemFullFlag = crate::Reg<log_mem_full_flag::LogMemFullFlagSpec>;
#[doc = "ASSIST_DEBUG_LOG_MEM_FULL_FLAG_REG"]
pub mod log_mem_full_flag;
#[doc = "C0RE_0_LASTPC_BEFORE_EXCEPTION (r) register accessor: ASSIST_DEBUG_C0RE_0_LASTPC_BEFORE_EXCEPTION\n\nYou can [`read`](crate::Reg::read) this register and get [`c0re_0_lastpc_before_exception::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@c0re_0_lastpc_before_exception`] module"]
#[doc(alias = "C0RE_0_LASTPC_BEFORE_EXCEPTION")]
pub type C0re0LastpcBeforeException = crate::Reg<c0re_0_lastpc_before_exception::C0re0LastpcBeforeExceptionSpec>;
#[doc = "ASSIST_DEBUG_C0RE_0_LASTPC_BEFORE_EXCEPTION"]
pub mod c0re_0_lastpc_before_exception;
#[doc = "C0RE_0_DEBUG_MODE (r) register accessor: ASSIST_DEBUG_C0RE_0_DEBUG_MODE\n\nYou can [`read`](crate::Reg::read) this register and get [`c0re_0_debug_mode::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@c0re_0_debug_mode`] module"]
#[doc(alias = "C0RE_0_DEBUG_MODE")]
pub type C0re0DebugMode = crate::Reg<c0re_0_debug_mode::C0re0DebugModeSpec>;
#[doc = "ASSIST_DEBUG_C0RE_0_DEBUG_MODE"]
pub mod c0re_0_debug_mode;
#[doc = "DATE (rw) register accessor: ASSIST_DEBUG_DATE_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`date::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`date::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@date`] module"]
#[doc(alias = "DATE")]
pub type Date = crate::Reg<date::DateSpec>;
#[doc = "ASSIST_DEBUG_DATE_REG"]
pub mod date;
