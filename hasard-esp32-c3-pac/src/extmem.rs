#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    icache_ctrl: IcacheCtrl,
    icache_ctrl1: IcacheCtrl1,
    icache_tag_power_ctrl: IcacheTagPowerCtrl,
    icache_prelock_ctrl: IcachePrelockCtrl,
    icache_prelock_sct0_addr: IcachePrelockSct0Addr,
    icache_prelock_sct1_addr: IcachePrelockSct1Addr,
    icache_prelock_sct_size: IcachePrelockSctSize,
    icache_lock_ctrl: IcacheLockCtrl,
    icache_lock_addr: IcacheLockAddr,
    icache_lock_size: IcacheLockSize,
    icache_sync_ctrl: IcacheSyncCtrl,
    icache_sync_addr: IcacheSyncAddr,
    icache_sync_size: IcacheSyncSize,
    icache_preload_ctrl: IcachePreloadCtrl,
    icache_preload_addr: IcachePreloadAddr,
    icache_preload_size: IcachePreloadSize,
    icache_autoload_ctrl: IcacheAutoloadCtrl,
    icache_autoload_sct0_addr: IcacheAutoloadSct0Addr,
    icache_autoload_sct0_size: IcacheAutoloadSct0Size,
    icache_autoload_sct1_addr: IcacheAutoloadSct1Addr,
    icache_autoload_sct1_size: IcacheAutoloadSct1Size,
    ibus_to_flash_start_vaddr: IbusToFlashStartVaddr,
    ibus_to_flash_end_vaddr: IbusToFlashEndVaddr,
    dbus_to_flash_start_vaddr: DbusToFlashStartVaddr,
    dbus_to_flash_end_vaddr: DbusToFlashEndVaddr,
    cache_acs_cnt_clr: CacheAcsCntClr,
    ibus_acs_miss_cnt: IbusAcsMissCnt,
    ibus_acs_cnt: IbusAcsCnt,
    dbus_acs_flash_miss_cnt: DbusAcsFlashMissCnt,
    dbus_acs_cnt: DbusAcsCnt,
    cache_ilg_int_ena: CacheIlgIntEna,
    cache_ilg_int_clr: CacheIlgIntClr,
    cache_ilg_int_st: CacheIlgIntSt,
    core0_acs_cache_int_ena: Core0AcsCacheIntEna,
    core0_acs_cache_int_clr: Core0AcsCacheIntClr,
    core0_acs_cache_int_st: Core0AcsCacheIntSt,
    core0_dbus_reject_st: Core0DbusRejectSt,
    core0_dbus_reject_vaddr: Core0DbusRejectVaddr,
    core0_ibus_reject_st: Core0IbusRejectSt,
    core0_ibus_reject_vaddr: Core0IbusRejectVaddr,
    cache_mmu_fault_content: CacheMmuFaultContent,
    cache_mmu_fault_vaddr: CacheMmuFaultVaddr,
    cache_wrap_around_ctrl: CacheWrapAroundCtrl,
    cache_mmu_power_ctrl: CacheMmuPowerCtrl,
    cache_state: CacheState,
    cache_encrypt_decrypt_record_disable: CacheEncryptDecryptRecordDisable,
    cache_encrypt_decrypt_clk_force_on: CacheEncryptDecryptClkForceOn,
    cache_preload_int_ctrl: CachePreloadIntCtrl,
    cache_sync_int_ctrl: CacheSyncIntCtrl,
    cache_mmu_owner: CacheMmuOwner,
    cache_conf_misc: CacheConfMisc,
    icache_freeze: IcacheFreeze,
    icache_atomic_operate_ena: IcacheAtomicOperateEna,
    cache_request: CacheRequest,
    ibus_pms_tbl_lock: IbusPmsTblLock,
    ibus_pms_tbl_boundary0: IbusPmsTblBoundary0,
    ibus_pms_tbl_boundary1: IbusPmsTblBoundary1,
    ibus_pms_tbl_boundary2: IbusPmsTblBoundary2,
    ibus_pms_tbl_attr: IbusPmsTblAttr,
    dbus_pms_tbl_lock: DbusPmsTblLock,
    dbus_pms_tbl_boundary0: DbusPmsTblBoundary0,
    dbus_pms_tbl_boundary1: DbusPmsTblBoundary1,
    dbus_pms_tbl_boundary2: DbusPmsTblBoundary2,
    dbus_pms_tbl_attr: DbusPmsTblAttr,
    clock_gate: ClockGate,
    _reserved65: [u8; 0x02f8],
    reg_date: RegDate,
}
impl RegisterBlock {
    #[doc = "0x00 - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn icache_ctrl(&self) -> &IcacheCtrl {
        &self.icache_ctrl
    }
    #[doc = "0x04 - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn icache_ctrl1(&self) -> &IcacheCtrl1 {
        &self.icache_ctrl1
    }
    #[doc = "0x08 - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn icache_tag_power_ctrl(&self) -> &IcacheTagPowerCtrl {
        &self.icache_tag_power_ctrl
    }
    #[doc = "0x0c - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn icache_prelock_ctrl(&self) -> &IcachePrelockCtrl {
        &self.icache_prelock_ctrl
    }
    #[doc = "0x10 - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn icache_prelock_sct0_addr(&self) -> &IcachePrelockSct0Addr {
        &self.icache_prelock_sct0_addr
    }
    #[doc = "0x14 - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn icache_prelock_sct1_addr(&self) -> &IcachePrelockSct1Addr {
        &self.icache_prelock_sct1_addr
    }
    #[doc = "0x18 - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn icache_prelock_sct_size(&self) -> &IcachePrelockSctSize {
        &self.icache_prelock_sct_size
    }
    #[doc = "0x1c - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn icache_lock_ctrl(&self) -> &IcacheLockCtrl {
        &self.icache_lock_ctrl
    }
    #[doc = "0x20 - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn icache_lock_addr(&self) -> &IcacheLockAddr {
        &self.icache_lock_addr
    }
    #[doc = "0x24 - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn icache_lock_size(&self) -> &IcacheLockSize {
        &self.icache_lock_size
    }
    #[doc = "0x28 - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn icache_sync_ctrl(&self) -> &IcacheSyncCtrl {
        &self.icache_sync_ctrl
    }
    #[doc = "0x2c - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn icache_sync_addr(&self) -> &IcacheSyncAddr {
        &self.icache_sync_addr
    }
    #[doc = "0x30 - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn icache_sync_size(&self) -> &IcacheSyncSize {
        &self.icache_sync_size
    }
    #[doc = "0x34 - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn icache_preload_ctrl(&self) -> &IcachePreloadCtrl {
        &self.icache_preload_ctrl
    }
    #[doc = "0x38 - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn icache_preload_addr(&self) -> &IcachePreloadAddr {
        &self.icache_preload_addr
    }
    #[doc = "0x3c - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn icache_preload_size(&self) -> &IcachePreloadSize {
        &self.icache_preload_size
    }
    #[doc = "0x40 - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn icache_autoload_ctrl(&self) -> &IcacheAutoloadCtrl {
        &self.icache_autoload_ctrl
    }
    #[doc = "0x44 - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn icache_autoload_sct0_addr(&self) -> &IcacheAutoloadSct0Addr {
        &self.icache_autoload_sct0_addr
    }
    #[doc = "0x48 - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn icache_autoload_sct0_size(&self) -> &IcacheAutoloadSct0Size {
        &self.icache_autoload_sct0_size
    }
    #[doc = "0x4c - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn icache_autoload_sct1_addr(&self) -> &IcacheAutoloadSct1Addr {
        &self.icache_autoload_sct1_addr
    }
    #[doc = "0x50 - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn icache_autoload_sct1_size(&self) -> &IcacheAutoloadSct1Size {
        &self.icache_autoload_sct1_size
    }
    #[doc = "0x54 - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn ibus_to_flash_start_vaddr(&self) -> &IbusToFlashStartVaddr {
        &self.ibus_to_flash_start_vaddr
    }
    #[doc = "0x58 - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn ibus_to_flash_end_vaddr(&self) -> &IbusToFlashEndVaddr {
        &self.ibus_to_flash_end_vaddr
    }
    #[doc = "0x5c - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn dbus_to_flash_start_vaddr(&self) -> &DbusToFlashStartVaddr {
        &self.dbus_to_flash_start_vaddr
    }
    #[doc = "0x60 - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn dbus_to_flash_end_vaddr(&self) -> &DbusToFlashEndVaddr {
        &self.dbus_to_flash_end_vaddr
    }
    #[doc = "0x64 - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn cache_acs_cnt_clr(&self) -> &CacheAcsCntClr {
        &self.cache_acs_cnt_clr
    }
    #[doc = "0x68 - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn ibus_acs_miss_cnt(&self) -> &IbusAcsMissCnt {
        &self.ibus_acs_miss_cnt
    }
    #[doc = "0x6c - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn ibus_acs_cnt(&self) -> &IbusAcsCnt {
        &self.ibus_acs_cnt
    }
    #[doc = "0x70 - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn dbus_acs_flash_miss_cnt(&self) -> &DbusAcsFlashMissCnt {
        &self.dbus_acs_flash_miss_cnt
    }
    #[doc = "0x74 - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn dbus_acs_cnt(&self) -> &DbusAcsCnt {
        &self.dbus_acs_cnt
    }
    #[doc = "0x78 - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn cache_ilg_int_ena(&self) -> &CacheIlgIntEna {
        &self.cache_ilg_int_ena
    }
    #[doc = "0x7c - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn cache_ilg_int_clr(&self) -> &CacheIlgIntClr {
        &self.cache_ilg_int_clr
    }
    #[doc = "0x80 - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn cache_ilg_int_st(&self) -> &CacheIlgIntSt {
        &self.cache_ilg_int_st
    }
    #[doc = "0x84 - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn core0_acs_cache_int_ena(&self) -> &Core0AcsCacheIntEna {
        &self.core0_acs_cache_int_ena
    }
    #[doc = "0x88 - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn core0_acs_cache_int_clr(&self) -> &Core0AcsCacheIntClr {
        &self.core0_acs_cache_int_clr
    }
    #[doc = "0x8c - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn core0_acs_cache_int_st(&self) -> &Core0AcsCacheIntSt {
        &self.core0_acs_cache_int_st
    }
    #[doc = "0x90 - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn core0_dbus_reject_st(&self) -> &Core0DbusRejectSt {
        &self.core0_dbus_reject_st
    }
    #[doc = "0x94 - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn core0_dbus_reject_vaddr(&self) -> &Core0DbusRejectVaddr {
        &self.core0_dbus_reject_vaddr
    }
    #[doc = "0x98 - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn core0_ibus_reject_st(&self) -> &Core0IbusRejectSt {
        &self.core0_ibus_reject_st
    }
    #[doc = "0x9c - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn core0_ibus_reject_vaddr(&self) -> &Core0IbusRejectVaddr {
        &self.core0_ibus_reject_vaddr
    }
    #[doc = "0xa0 - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn cache_mmu_fault_content(&self) -> &CacheMmuFaultContent {
        &self.cache_mmu_fault_content
    }
    #[doc = "0xa4 - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn cache_mmu_fault_vaddr(&self) -> &CacheMmuFaultVaddr {
        &self.cache_mmu_fault_vaddr
    }
    #[doc = "0xa8 - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn cache_wrap_around_ctrl(&self) -> &CacheWrapAroundCtrl {
        &self.cache_wrap_around_ctrl
    }
    #[doc = "0xac - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn cache_mmu_power_ctrl(&self) -> &CacheMmuPowerCtrl {
        &self.cache_mmu_power_ctrl
    }
    #[doc = "0xb0 - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn cache_state(&self) -> &CacheState {
        &self.cache_state
    }
    #[doc = "0xb4 - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn cache_encrypt_decrypt_record_disable(&self) -> &CacheEncryptDecryptRecordDisable {
        &self.cache_encrypt_decrypt_record_disable
    }
    #[doc = "0xb8 - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn cache_encrypt_decrypt_clk_force_on(&self) -> &CacheEncryptDecryptClkForceOn {
        &self.cache_encrypt_decrypt_clk_force_on
    }
    #[doc = "0xbc - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn cache_preload_int_ctrl(&self) -> &CachePreloadIntCtrl {
        &self.cache_preload_int_ctrl
    }
    #[doc = "0xc0 - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn cache_sync_int_ctrl(&self) -> &CacheSyncIntCtrl {
        &self.cache_sync_int_ctrl
    }
    #[doc = "0xc4 - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn cache_mmu_owner(&self) -> &CacheMmuOwner {
        &self.cache_mmu_owner
    }
    #[doc = "0xc8 - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn cache_conf_misc(&self) -> &CacheConfMisc {
        &self.cache_conf_misc
    }
    #[doc = "0xcc - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn icache_freeze(&self) -> &IcacheFreeze {
        &self.icache_freeze
    }
    #[doc = "0xd0 - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn icache_atomic_operate_ena(&self) -> &IcacheAtomicOperateEna {
        &self.icache_atomic_operate_ena
    }
    #[doc = "0xd4 - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn cache_request(&self) -> &CacheRequest {
        &self.cache_request
    }
    #[doc = "0xd8 - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn ibus_pms_tbl_lock(&self) -> &IbusPmsTblLock {
        &self.ibus_pms_tbl_lock
    }
    #[doc = "0xdc - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn ibus_pms_tbl_boundary0(&self) -> &IbusPmsTblBoundary0 {
        &self.ibus_pms_tbl_boundary0
    }
    #[doc = "0xe0 - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn ibus_pms_tbl_boundary1(&self) -> &IbusPmsTblBoundary1 {
        &self.ibus_pms_tbl_boundary1
    }
    #[doc = "0xe4 - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn ibus_pms_tbl_boundary2(&self) -> &IbusPmsTblBoundary2 {
        &self.ibus_pms_tbl_boundary2
    }
    #[doc = "0xe8 - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn ibus_pms_tbl_attr(&self) -> &IbusPmsTblAttr {
        &self.ibus_pms_tbl_attr
    }
    #[doc = "0xec - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn dbus_pms_tbl_lock(&self) -> &DbusPmsTblLock {
        &self.dbus_pms_tbl_lock
    }
    #[doc = "0xf0 - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn dbus_pms_tbl_boundary0(&self) -> &DbusPmsTblBoundary0 {
        &self.dbus_pms_tbl_boundary0
    }
    #[doc = "0xf4 - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn dbus_pms_tbl_boundary1(&self) -> &DbusPmsTblBoundary1 {
        &self.dbus_pms_tbl_boundary1
    }
    #[doc = "0xf8 - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn dbus_pms_tbl_boundary2(&self) -> &DbusPmsTblBoundary2 {
        &self.dbus_pms_tbl_boundary2
    }
    #[doc = "0xfc - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn dbus_pms_tbl_attr(&self) -> &DbusPmsTblAttr {
        &self.dbus_pms_tbl_attr
    }
    #[doc = "0x100 - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn clock_gate(&self) -> &ClockGate {
        &self.clock_gate
    }
    #[doc = "0x3fc - This description will be updated in the near future."]
    #[inline(always)]
    pub const fn reg_date(&self) -> &RegDate {
        &self.reg_date
    }
}
#[doc = "ICACHE_CTRL (rw) register accessor: This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`icache_ctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`icache_ctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@icache_ctrl`] module"]
#[doc(alias = "ICACHE_CTRL")]
pub type IcacheCtrl = crate::Reg<icache_ctrl::IcacheCtrlSpec>;
#[doc = "This description will be updated in the near future."]
pub mod icache_ctrl;
#[doc = "ICACHE_CTRL1 (rw) register accessor: This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`icache_ctrl1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`icache_ctrl1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@icache_ctrl1`] module"]
#[doc(alias = "ICACHE_CTRL1")]
pub type IcacheCtrl1 = crate::Reg<icache_ctrl1::IcacheCtrl1Spec>;
#[doc = "This description will be updated in the near future."]
pub mod icache_ctrl1;
#[doc = "ICACHE_TAG_POWER_CTRL (rw) register accessor: This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`icache_tag_power_ctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`icache_tag_power_ctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@icache_tag_power_ctrl`] module"]
#[doc(alias = "ICACHE_TAG_POWER_CTRL")]
pub type IcacheTagPowerCtrl = crate::Reg<icache_tag_power_ctrl::IcacheTagPowerCtrlSpec>;
#[doc = "This description will be updated in the near future."]
pub mod icache_tag_power_ctrl;
#[doc = "ICACHE_PRELOCK_CTRL (rw) register accessor: This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`icache_prelock_ctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`icache_prelock_ctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@icache_prelock_ctrl`] module"]
#[doc(alias = "ICACHE_PRELOCK_CTRL")]
pub type IcachePrelockCtrl = crate::Reg<icache_prelock_ctrl::IcachePrelockCtrlSpec>;
#[doc = "This description will be updated in the near future."]
pub mod icache_prelock_ctrl;
#[doc = "ICACHE_PRELOCK_SCT0_ADDR (rw) register accessor: This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`icache_prelock_sct0_addr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`icache_prelock_sct0_addr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@icache_prelock_sct0_addr`] module"]
#[doc(alias = "ICACHE_PRELOCK_SCT0_ADDR")]
pub type IcachePrelockSct0Addr = crate::Reg<icache_prelock_sct0_addr::IcachePrelockSct0AddrSpec>;
#[doc = "This description will be updated in the near future."]
pub mod icache_prelock_sct0_addr;
#[doc = "ICACHE_PRELOCK_SCT1_ADDR (rw) register accessor: This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`icache_prelock_sct1_addr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`icache_prelock_sct1_addr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@icache_prelock_sct1_addr`] module"]
#[doc(alias = "ICACHE_PRELOCK_SCT1_ADDR")]
pub type IcachePrelockSct1Addr = crate::Reg<icache_prelock_sct1_addr::IcachePrelockSct1AddrSpec>;
#[doc = "This description will be updated in the near future."]
pub mod icache_prelock_sct1_addr;
#[doc = "ICACHE_PRELOCK_SCT_SIZE (rw) register accessor: This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`icache_prelock_sct_size::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`icache_prelock_sct_size::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@icache_prelock_sct_size`] module"]
#[doc(alias = "ICACHE_PRELOCK_SCT_SIZE")]
pub type IcachePrelockSctSize = crate::Reg<icache_prelock_sct_size::IcachePrelockSctSizeSpec>;
#[doc = "This description will be updated in the near future."]
pub mod icache_prelock_sct_size;
#[doc = "ICACHE_LOCK_CTRL (rw) register accessor: This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`icache_lock_ctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`icache_lock_ctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@icache_lock_ctrl`] module"]
#[doc(alias = "ICACHE_LOCK_CTRL")]
pub type IcacheLockCtrl = crate::Reg<icache_lock_ctrl::IcacheLockCtrlSpec>;
#[doc = "This description will be updated in the near future."]
pub mod icache_lock_ctrl;
#[doc = "ICACHE_LOCK_ADDR (rw) register accessor: This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`icache_lock_addr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`icache_lock_addr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@icache_lock_addr`] module"]
#[doc(alias = "ICACHE_LOCK_ADDR")]
pub type IcacheLockAddr = crate::Reg<icache_lock_addr::IcacheLockAddrSpec>;
#[doc = "This description will be updated in the near future."]
pub mod icache_lock_addr;
#[doc = "ICACHE_LOCK_SIZE (rw) register accessor: This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`icache_lock_size::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`icache_lock_size::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@icache_lock_size`] module"]
#[doc(alias = "ICACHE_LOCK_SIZE")]
pub type IcacheLockSize = crate::Reg<icache_lock_size::IcacheLockSizeSpec>;
#[doc = "This description will be updated in the near future."]
pub mod icache_lock_size;
#[doc = "ICACHE_SYNC_CTRL (rw) register accessor: This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`icache_sync_ctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`icache_sync_ctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@icache_sync_ctrl`] module"]
#[doc(alias = "ICACHE_SYNC_CTRL")]
pub type IcacheSyncCtrl = crate::Reg<icache_sync_ctrl::IcacheSyncCtrlSpec>;
#[doc = "This description will be updated in the near future."]
pub mod icache_sync_ctrl;
#[doc = "ICACHE_SYNC_ADDR (rw) register accessor: This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`icache_sync_addr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`icache_sync_addr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@icache_sync_addr`] module"]
#[doc(alias = "ICACHE_SYNC_ADDR")]
pub type IcacheSyncAddr = crate::Reg<icache_sync_addr::IcacheSyncAddrSpec>;
#[doc = "This description will be updated in the near future."]
pub mod icache_sync_addr;
#[doc = "ICACHE_SYNC_SIZE (rw) register accessor: This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`icache_sync_size::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`icache_sync_size::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@icache_sync_size`] module"]
#[doc(alias = "ICACHE_SYNC_SIZE")]
pub type IcacheSyncSize = crate::Reg<icache_sync_size::IcacheSyncSizeSpec>;
#[doc = "This description will be updated in the near future."]
pub mod icache_sync_size;
#[doc = "ICACHE_PRELOAD_CTRL (rw) register accessor: This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`icache_preload_ctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`icache_preload_ctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@icache_preload_ctrl`] module"]
#[doc(alias = "ICACHE_PRELOAD_CTRL")]
pub type IcachePreloadCtrl = crate::Reg<icache_preload_ctrl::IcachePreloadCtrlSpec>;
#[doc = "This description will be updated in the near future."]
pub mod icache_preload_ctrl;
#[doc = "ICACHE_PRELOAD_ADDR (rw) register accessor: This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`icache_preload_addr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`icache_preload_addr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@icache_preload_addr`] module"]
#[doc(alias = "ICACHE_PRELOAD_ADDR")]
pub type IcachePreloadAddr = crate::Reg<icache_preload_addr::IcachePreloadAddrSpec>;
#[doc = "This description will be updated in the near future."]
pub mod icache_preload_addr;
#[doc = "ICACHE_PRELOAD_SIZE (rw) register accessor: This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`icache_preload_size::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`icache_preload_size::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@icache_preload_size`] module"]
#[doc(alias = "ICACHE_PRELOAD_SIZE")]
pub type IcachePreloadSize = crate::Reg<icache_preload_size::IcachePreloadSizeSpec>;
#[doc = "This description will be updated in the near future."]
pub mod icache_preload_size;
#[doc = "ICACHE_AUTOLOAD_CTRL (rw) register accessor: This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`icache_autoload_ctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`icache_autoload_ctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@icache_autoload_ctrl`] module"]
#[doc(alias = "ICACHE_AUTOLOAD_CTRL")]
pub type IcacheAutoloadCtrl = crate::Reg<icache_autoload_ctrl::IcacheAutoloadCtrlSpec>;
#[doc = "This description will be updated in the near future."]
pub mod icache_autoload_ctrl;
#[doc = "ICACHE_AUTOLOAD_SCT0_ADDR (rw) register accessor: This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`icache_autoload_sct0_addr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`icache_autoload_sct0_addr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@icache_autoload_sct0_addr`] module"]
#[doc(alias = "ICACHE_AUTOLOAD_SCT0_ADDR")]
pub type IcacheAutoloadSct0Addr = crate::Reg<icache_autoload_sct0_addr::IcacheAutoloadSct0AddrSpec>;
#[doc = "This description will be updated in the near future."]
pub mod icache_autoload_sct0_addr;
#[doc = "ICACHE_AUTOLOAD_SCT0_SIZE (rw) register accessor: This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`icache_autoload_sct0_size::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`icache_autoload_sct0_size::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@icache_autoload_sct0_size`] module"]
#[doc(alias = "ICACHE_AUTOLOAD_SCT0_SIZE")]
pub type IcacheAutoloadSct0Size = crate::Reg<icache_autoload_sct0_size::IcacheAutoloadSct0SizeSpec>;
#[doc = "This description will be updated in the near future."]
pub mod icache_autoload_sct0_size;
#[doc = "ICACHE_AUTOLOAD_SCT1_ADDR (rw) register accessor: This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`icache_autoload_sct1_addr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`icache_autoload_sct1_addr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@icache_autoload_sct1_addr`] module"]
#[doc(alias = "ICACHE_AUTOLOAD_SCT1_ADDR")]
pub type IcacheAutoloadSct1Addr = crate::Reg<icache_autoload_sct1_addr::IcacheAutoloadSct1AddrSpec>;
#[doc = "This description will be updated in the near future."]
pub mod icache_autoload_sct1_addr;
#[doc = "ICACHE_AUTOLOAD_SCT1_SIZE (rw) register accessor: This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`icache_autoload_sct1_size::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`icache_autoload_sct1_size::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@icache_autoload_sct1_size`] module"]
#[doc(alias = "ICACHE_AUTOLOAD_SCT1_SIZE")]
pub type IcacheAutoloadSct1Size = crate::Reg<icache_autoload_sct1_size::IcacheAutoloadSct1SizeSpec>;
#[doc = "This description will be updated in the near future."]
pub mod icache_autoload_sct1_size;
#[doc = "IBUS_TO_FLASH_START_VADDR (rw) register accessor: This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`ibus_to_flash_start_vaddr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ibus_to_flash_start_vaddr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ibus_to_flash_start_vaddr`] module"]
#[doc(alias = "IBUS_TO_FLASH_START_VADDR")]
pub type IbusToFlashStartVaddr = crate::Reg<ibus_to_flash_start_vaddr::IbusToFlashStartVaddrSpec>;
#[doc = "This description will be updated in the near future."]
pub mod ibus_to_flash_start_vaddr;
#[doc = "IBUS_TO_FLASH_END_VADDR (rw) register accessor: This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`ibus_to_flash_end_vaddr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ibus_to_flash_end_vaddr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ibus_to_flash_end_vaddr`] module"]
#[doc(alias = "IBUS_TO_FLASH_END_VADDR")]
pub type IbusToFlashEndVaddr = crate::Reg<ibus_to_flash_end_vaddr::IbusToFlashEndVaddrSpec>;
#[doc = "This description will be updated in the near future."]
pub mod ibus_to_flash_end_vaddr;
#[doc = "DBUS_TO_FLASH_START_VADDR (rw) register accessor: This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`dbus_to_flash_start_vaddr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dbus_to_flash_start_vaddr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dbus_to_flash_start_vaddr`] module"]
#[doc(alias = "DBUS_TO_FLASH_START_VADDR")]
pub type DbusToFlashStartVaddr = crate::Reg<dbus_to_flash_start_vaddr::DbusToFlashStartVaddrSpec>;
#[doc = "This description will be updated in the near future."]
pub mod dbus_to_flash_start_vaddr;
#[doc = "DBUS_TO_FLASH_END_VADDR (rw) register accessor: This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`dbus_to_flash_end_vaddr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dbus_to_flash_end_vaddr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dbus_to_flash_end_vaddr`] module"]
#[doc(alias = "DBUS_TO_FLASH_END_VADDR")]
pub type DbusToFlashEndVaddr = crate::Reg<dbus_to_flash_end_vaddr::DbusToFlashEndVaddrSpec>;
#[doc = "This description will be updated in the near future."]
pub mod dbus_to_flash_end_vaddr;
#[doc = "CACHE_ACS_CNT_CLR (w) register accessor: This description will be updated in the near future.\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cache_acs_cnt_clr::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cache_acs_cnt_clr`] module"]
#[doc(alias = "CACHE_ACS_CNT_CLR")]
pub type CacheAcsCntClr = crate::Reg<cache_acs_cnt_clr::CacheAcsCntClrSpec>;
#[doc = "This description will be updated in the near future."]
pub mod cache_acs_cnt_clr;
#[doc = "IBUS_ACS_MISS_CNT (r) register accessor: This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`ibus_acs_miss_cnt::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ibus_acs_miss_cnt`] module"]
#[doc(alias = "IBUS_ACS_MISS_CNT")]
pub type IbusAcsMissCnt = crate::Reg<ibus_acs_miss_cnt::IbusAcsMissCntSpec>;
#[doc = "This description will be updated in the near future."]
pub mod ibus_acs_miss_cnt;
#[doc = "IBUS_ACS_CNT (r) register accessor: This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`ibus_acs_cnt::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ibus_acs_cnt`] module"]
#[doc(alias = "IBUS_ACS_CNT")]
pub type IbusAcsCnt = crate::Reg<ibus_acs_cnt::IbusAcsCntSpec>;
#[doc = "This description will be updated in the near future."]
pub mod ibus_acs_cnt;
#[doc = "DBUS_ACS_FLASH_MISS_CNT (r) register accessor: This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`dbus_acs_flash_miss_cnt::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dbus_acs_flash_miss_cnt`] module"]
#[doc(alias = "DBUS_ACS_FLASH_MISS_CNT")]
pub type DbusAcsFlashMissCnt = crate::Reg<dbus_acs_flash_miss_cnt::DbusAcsFlashMissCntSpec>;
#[doc = "This description will be updated in the near future."]
pub mod dbus_acs_flash_miss_cnt;
#[doc = "DBUS_ACS_CNT (r) register accessor: This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`dbus_acs_cnt::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dbus_acs_cnt`] module"]
#[doc(alias = "DBUS_ACS_CNT")]
pub type DbusAcsCnt = crate::Reg<dbus_acs_cnt::DbusAcsCntSpec>;
#[doc = "This description will be updated in the near future."]
pub mod dbus_acs_cnt;
#[doc = "CACHE_ILG_INT_ENA (rw) register accessor: This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`cache_ilg_int_ena::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cache_ilg_int_ena::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cache_ilg_int_ena`] module"]
#[doc(alias = "CACHE_ILG_INT_ENA")]
pub type CacheIlgIntEna = crate::Reg<cache_ilg_int_ena::CacheIlgIntEnaSpec>;
#[doc = "This description will be updated in the near future."]
pub mod cache_ilg_int_ena;
#[doc = "CACHE_ILG_INT_CLR (w) register accessor: This description will be updated in the near future.\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cache_ilg_int_clr::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cache_ilg_int_clr`] module"]
#[doc(alias = "CACHE_ILG_INT_CLR")]
pub type CacheIlgIntClr = crate::Reg<cache_ilg_int_clr::CacheIlgIntClrSpec>;
#[doc = "This description will be updated in the near future."]
pub mod cache_ilg_int_clr;
#[doc = "CACHE_ILG_INT_ST (r) register accessor: This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`cache_ilg_int_st::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cache_ilg_int_st`] module"]
#[doc(alias = "CACHE_ILG_INT_ST")]
pub type CacheIlgIntSt = crate::Reg<cache_ilg_int_st::CacheIlgIntStSpec>;
#[doc = "This description will be updated in the near future."]
pub mod cache_ilg_int_st;
#[doc = "CORE0_ACS_CACHE_INT_ENA (rw) register accessor: This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`core0_acs_cache_int_ena::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`core0_acs_cache_int_ena::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@core0_acs_cache_int_ena`] module"]
#[doc(alias = "CORE0_ACS_CACHE_INT_ENA")]
pub type Core0AcsCacheIntEna = crate::Reg<core0_acs_cache_int_ena::Core0AcsCacheIntEnaSpec>;
#[doc = "This description will be updated in the near future."]
pub mod core0_acs_cache_int_ena;
#[doc = "CORE0_ACS_CACHE_INT_CLR (w) register accessor: This description will be updated in the near future.\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`core0_acs_cache_int_clr::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@core0_acs_cache_int_clr`] module"]
#[doc(alias = "CORE0_ACS_CACHE_INT_CLR")]
pub type Core0AcsCacheIntClr = crate::Reg<core0_acs_cache_int_clr::Core0AcsCacheIntClrSpec>;
#[doc = "This description will be updated in the near future."]
pub mod core0_acs_cache_int_clr;
#[doc = "CORE0_ACS_CACHE_INT_ST (r) register accessor: This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`core0_acs_cache_int_st::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@core0_acs_cache_int_st`] module"]
#[doc(alias = "CORE0_ACS_CACHE_INT_ST")]
pub type Core0AcsCacheIntSt = crate::Reg<core0_acs_cache_int_st::Core0AcsCacheIntStSpec>;
#[doc = "This description will be updated in the near future."]
pub mod core0_acs_cache_int_st;
#[doc = "CORE0_DBUS_REJECT_ST (r) register accessor: This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`core0_dbus_reject_st::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@core0_dbus_reject_st`] module"]
#[doc(alias = "CORE0_DBUS_REJECT_ST")]
pub type Core0DbusRejectSt = crate::Reg<core0_dbus_reject_st::Core0DbusRejectStSpec>;
#[doc = "This description will be updated in the near future."]
pub mod core0_dbus_reject_st;
#[doc = "CORE0_DBUS_REJECT_VADDR (r) register accessor: This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`core0_dbus_reject_vaddr::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@core0_dbus_reject_vaddr`] module"]
#[doc(alias = "CORE0_DBUS_REJECT_VADDR")]
pub type Core0DbusRejectVaddr = crate::Reg<core0_dbus_reject_vaddr::Core0DbusRejectVaddrSpec>;
#[doc = "This description will be updated in the near future."]
pub mod core0_dbus_reject_vaddr;
#[doc = "CORE0_IBUS_REJECT_ST (r) register accessor: This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`core0_ibus_reject_st::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@core0_ibus_reject_st`] module"]
#[doc(alias = "CORE0_IBUS_REJECT_ST")]
pub type Core0IbusRejectSt = crate::Reg<core0_ibus_reject_st::Core0IbusRejectStSpec>;
#[doc = "This description will be updated in the near future."]
pub mod core0_ibus_reject_st;
#[doc = "CORE0_IBUS_REJECT_VADDR (r) register accessor: This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`core0_ibus_reject_vaddr::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@core0_ibus_reject_vaddr`] module"]
#[doc(alias = "CORE0_IBUS_REJECT_VADDR")]
pub type Core0IbusRejectVaddr = crate::Reg<core0_ibus_reject_vaddr::Core0IbusRejectVaddrSpec>;
#[doc = "This description will be updated in the near future."]
pub mod core0_ibus_reject_vaddr;
#[doc = "CACHE_MMU_FAULT_CONTENT (r) register accessor: This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`cache_mmu_fault_content::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cache_mmu_fault_content`] module"]
#[doc(alias = "CACHE_MMU_FAULT_CONTENT")]
pub type CacheMmuFaultContent = crate::Reg<cache_mmu_fault_content::CacheMmuFaultContentSpec>;
#[doc = "This description will be updated in the near future."]
pub mod cache_mmu_fault_content;
#[doc = "CACHE_MMU_FAULT_VADDR (r) register accessor: This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`cache_mmu_fault_vaddr::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cache_mmu_fault_vaddr`] module"]
#[doc(alias = "CACHE_MMU_FAULT_VADDR")]
pub type CacheMmuFaultVaddr = crate::Reg<cache_mmu_fault_vaddr::CacheMmuFaultVaddrSpec>;
#[doc = "This description will be updated in the near future."]
pub mod cache_mmu_fault_vaddr;
#[doc = "CACHE_WRAP_AROUND_CTRL (rw) register accessor: This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`cache_wrap_around_ctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cache_wrap_around_ctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cache_wrap_around_ctrl`] module"]
#[doc(alias = "CACHE_WRAP_AROUND_CTRL")]
pub type CacheWrapAroundCtrl = crate::Reg<cache_wrap_around_ctrl::CacheWrapAroundCtrlSpec>;
#[doc = "This description will be updated in the near future."]
pub mod cache_wrap_around_ctrl;
#[doc = "CACHE_MMU_POWER_CTRL (rw) register accessor: This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`cache_mmu_power_ctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cache_mmu_power_ctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cache_mmu_power_ctrl`] module"]
#[doc(alias = "CACHE_MMU_POWER_CTRL")]
pub type CacheMmuPowerCtrl = crate::Reg<cache_mmu_power_ctrl::CacheMmuPowerCtrlSpec>;
#[doc = "This description will be updated in the near future."]
pub mod cache_mmu_power_ctrl;
#[doc = "CACHE_STATE (r) register accessor: This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`cache_state::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cache_state`] module"]
#[doc(alias = "CACHE_STATE")]
pub type CacheState = crate::Reg<cache_state::CacheStateSpec>;
#[doc = "This description will be updated in the near future."]
pub mod cache_state;
#[doc = "CACHE_ENCRYPT_DECRYPT_RECORD_DISABLE (rw) register accessor: This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`cache_encrypt_decrypt_record_disable::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cache_encrypt_decrypt_record_disable::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cache_encrypt_decrypt_record_disable`] module"]
#[doc(alias = "CACHE_ENCRYPT_DECRYPT_RECORD_DISABLE")]
pub type CacheEncryptDecryptRecordDisable =
    crate::Reg<cache_encrypt_decrypt_record_disable::CacheEncryptDecryptRecordDisableSpec>;
#[doc = "This description will be updated in the near future."]
pub mod cache_encrypt_decrypt_record_disable;
#[doc = "CACHE_ENCRYPT_DECRYPT_CLK_FORCE_ON (rw) register accessor: This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`cache_encrypt_decrypt_clk_force_on::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cache_encrypt_decrypt_clk_force_on::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cache_encrypt_decrypt_clk_force_on`] module"]
#[doc(alias = "CACHE_ENCRYPT_DECRYPT_CLK_FORCE_ON")]
pub type CacheEncryptDecryptClkForceOn =
    crate::Reg<cache_encrypt_decrypt_clk_force_on::CacheEncryptDecryptClkForceOnSpec>;
#[doc = "This description will be updated in the near future."]
pub mod cache_encrypt_decrypt_clk_force_on;
#[doc = "CACHE_PRELOAD_INT_CTRL (rw) register accessor: This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`cache_preload_int_ctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cache_preload_int_ctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cache_preload_int_ctrl`] module"]
#[doc(alias = "CACHE_PRELOAD_INT_CTRL")]
pub type CachePreloadIntCtrl = crate::Reg<cache_preload_int_ctrl::CachePreloadIntCtrlSpec>;
#[doc = "This description will be updated in the near future."]
pub mod cache_preload_int_ctrl;
#[doc = "CACHE_SYNC_INT_CTRL (rw) register accessor: This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`cache_sync_int_ctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cache_sync_int_ctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cache_sync_int_ctrl`] module"]
#[doc(alias = "CACHE_SYNC_INT_CTRL")]
pub type CacheSyncIntCtrl = crate::Reg<cache_sync_int_ctrl::CacheSyncIntCtrlSpec>;
#[doc = "This description will be updated in the near future."]
pub mod cache_sync_int_ctrl;
#[doc = "CACHE_MMU_OWNER (rw) register accessor: This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`cache_mmu_owner::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cache_mmu_owner::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cache_mmu_owner`] module"]
#[doc(alias = "CACHE_MMU_OWNER")]
pub type CacheMmuOwner = crate::Reg<cache_mmu_owner::CacheMmuOwnerSpec>;
#[doc = "This description will be updated in the near future."]
pub mod cache_mmu_owner;
#[doc = "CACHE_CONF_MISC (rw) register accessor: This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`cache_conf_misc::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cache_conf_misc::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cache_conf_misc`] module"]
#[doc(alias = "CACHE_CONF_MISC")]
pub type CacheConfMisc = crate::Reg<cache_conf_misc::CacheConfMiscSpec>;
#[doc = "This description will be updated in the near future."]
pub mod cache_conf_misc;
#[doc = "ICACHE_FREEZE (rw) register accessor: This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`icache_freeze::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`icache_freeze::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@icache_freeze`] module"]
#[doc(alias = "ICACHE_FREEZE")]
pub type IcacheFreeze = crate::Reg<icache_freeze::IcacheFreezeSpec>;
#[doc = "This description will be updated in the near future."]
pub mod icache_freeze;
#[doc = "ICACHE_ATOMIC_OPERATE_ENA (rw) register accessor: This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`icache_atomic_operate_ena::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`icache_atomic_operate_ena::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@icache_atomic_operate_ena`] module"]
#[doc(alias = "ICACHE_ATOMIC_OPERATE_ENA")]
pub type IcacheAtomicOperateEna = crate::Reg<icache_atomic_operate_ena::IcacheAtomicOperateEnaSpec>;
#[doc = "This description will be updated in the near future."]
pub mod icache_atomic_operate_ena;
#[doc = "CACHE_REQUEST (rw) register accessor: This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`cache_request::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cache_request::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cache_request`] module"]
#[doc(alias = "CACHE_REQUEST")]
pub type CacheRequest = crate::Reg<cache_request::CacheRequestSpec>;
#[doc = "This description will be updated in the near future."]
pub mod cache_request;
#[doc = "IBUS_PMS_TBL_LOCK (rw) register accessor: This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`ibus_pms_tbl_lock::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ibus_pms_tbl_lock::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ibus_pms_tbl_lock`] module"]
#[doc(alias = "IBUS_PMS_TBL_LOCK")]
pub type IbusPmsTblLock = crate::Reg<ibus_pms_tbl_lock::IbusPmsTblLockSpec>;
#[doc = "This description will be updated in the near future."]
pub mod ibus_pms_tbl_lock;
#[doc = "IBUS_PMS_TBL_BOUNDARY0 (rw) register accessor: This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`ibus_pms_tbl_boundary0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ibus_pms_tbl_boundary0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ibus_pms_tbl_boundary0`] module"]
#[doc(alias = "IBUS_PMS_TBL_BOUNDARY0")]
pub type IbusPmsTblBoundary0 = crate::Reg<ibus_pms_tbl_boundary0::IbusPmsTblBoundary0Spec>;
#[doc = "This description will be updated in the near future."]
pub mod ibus_pms_tbl_boundary0;
#[doc = "IBUS_PMS_TBL_BOUNDARY1 (rw) register accessor: This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`ibus_pms_tbl_boundary1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ibus_pms_tbl_boundary1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ibus_pms_tbl_boundary1`] module"]
#[doc(alias = "IBUS_PMS_TBL_BOUNDARY1")]
pub type IbusPmsTblBoundary1 = crate::Reg<ibus_pms_tbl_boundary1::IbusPmsTblBoundary1Spec>;
#[doc = "This description will be updated in the near future."]
pub mod ibus_pms_tbl_boundary1;
#[doc = "IBUS_PMS_TBL_BOUNDARY2 (rw) register accessor: This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`ibus_pms_tbl_boundary2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ibus_pms_tbl_boundary2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ibus_pms_tbl_boundary2`] module"]
#[doc(alias = "IBUS_PMS_TBL_BOUNDARY2")]
pub type IbusPmsTblBoundary2 = crate::Reg<ibus_pms_tbl_boundary2::IbusPmsTblBoundary2Spec>;
#[doc = "This description will be updated in the near future."]
pub mod ibus_pms_tbl_boundary2;
#[doc = "IBUS_PMS_TBL_ATTR (rw) register accessor: This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`ibus_pms_tbl_attr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ibus_pms_tbl_attr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ibus_pms_tbl_attr`] module"]
#[doc(alias = "IBUS_PMS_TBL_ATTR")]
pub type IbusPmsTblAttr = crate::Reg<ibus_pms_tbl_attr::IbusPmsTblAttrSpec>;
#[doc = "This description will be updated in the near future."]
pub mod ibus_pms_tbl_attr;
#[doc = "DBUS_PMS_TBL_LOCK (rw) register accessor: This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`dbus_pms_tbl_lock::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dbus_pms_tbl_lock::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dbus_pms_tbl_lock`] module"]
#[doc(alias = "DBUS_PMS_TBL_LOCK")]
pub type DbusPmsTblLock = crate::Reg<dbus_pms_tbl_lock::DbusPmsTblLockSpec>;
#[doc = "This description will be updated in the near future."]
pub mod dbus_pms_tbl_lock;
#[doc = "DBUS_PMS_TBL_BOUNDARY0 (rw) register accessor: This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`dbus_pms_tbl_boundary0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dbus_pms_tbl_boundary0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dbus_pms_tbl_boundary0`] module"]
#[doc(alias = "DBUS_PMS_TBL_BOUNDARY0")]
pub type DbusPmsTblBoundary0 = crate::Reg<dbus_pms_tbl_boundary0::DbusPmsTblBoundary0Spec>;
#[doc = "This description will be updated in the near future."]
pub mod dbus_pms_tbl_boundary0;
#[doc = "DBUS_PMS_TBL_BOUNDARY1 (rw) register accessor: This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`dbus_pms_tbl_boundary1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dbus_pms_tbl_boundary1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dbus_pms_tbl_boundary1`] module"]
#[doc(alias = "DBUS_PMS_TBL_BOUNDARY1")]
pub type DbusPmsTblBoundary1 = crate::Reg<dbus_pms_tbl_boundary1::DbusPmsTblBoundary1Spec>;
#[doc = "This description will be updated in the near future."]
pub mod dbus_pms_tbl_boundary1;
#[doc = "DBUS_PMS_TBL_BOUNDARY2 (rw) register accessor: This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`dbus_pms_tbl_boundary2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dbus_pms_tbl_boundary2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dbus_pms_tbl_boundary2`] module"]
#[doc(alias = "DBUS_PMS_TBL_BOUNDARY2")]
pub type DbusPmsTblBoundary2 = crate::Reg<dbus_pms_tbl_boundary2::DbusPmsTblBoundary2Spec>;
#[doc = "This description will be updated in the near future."]
pub mod dbus_pms_tbl_boundary2;
#[doc = "DBUS_PMS_TBL_ATTR (rw) register accessor: This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`dbus_pms_tbl_attr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dbus_pms_tbl_attr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dbus_pms_tbl_attr`] module"]
#[doc(alias = "DBUS_PMS_TBL_ATTR")]
pub type DbusPmsTblAttr = crate::Reg<dbus_pms_tbl_attr::DbusPmsTblAttrSpec>;
#[doc = "This description will be updated in the near future."]
pub mod dbus_pms_tbl_attr;
#[doc = "CLOCK_GATE (rw) register accessor: This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`clock_gate::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`clock_gate::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@clock_gate`] module"]
#[doc(alias = "CLOCK_GATE")]
pub type ClockGate = crate::Reg<clock_gate::ClockGateSpec>;
#[doc = "This description will be updated in the near future."]
pub mod clock_gate;
#[doc = "REG_DATE (rw) register accessor: This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`reg_date::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`reg_date::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@reg_date`] module"]
#[doc(alias = "REG_DATE")]
pub type RegDate = crate::Reg<reg_date::RegDateSpec>;
#[doc = "This description will be updated in the near future."]
pub mod reg_date;
