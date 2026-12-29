#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    sysclk_conf: SysclkConf,
    tick_conf: TickConf,
    clk_out_en: ClkOutEn,
    wifi_bb_cfg: WifiBbCfg,
    wifi_bb_cfg_2: WifiBbCfg2,
    wifi_clk_en: WifiClkEn,
    wifi_rst_en: WifiRstEn,
    host_inf_sel: HostInfSel,
    ext_mem_pms_lock: ExtMemPmsLock,
    _reserved9: [u8; 0x04],
    flash_ace0_attr: FlashAce0Attr,
    flash_ace1_attr: FlashAce1Attr,
    flash_ace2_attr: FlashAce2Attr,
    flash_ace3_attr: FlashAce3Attr,
    flash_ace0_addr: FlashAce0Addr,
    flash_ace1_addr: FlashAce1Addr,
    flash_ace2_addr: FlashAce2Addr,
    flash_ace3_addr: FlashAce3Addr,
    flash_ace0_size: FlashAce0Size,
    flash_ace1_size: FlashAce1Size,
    flash_ace2_size: FlashAce2Size,
    flash_ace3_size: FlashAce3Size,
    _reserved21: [u8; 0x30],
    spi_mem_pms_ctrl: SpiMemPmsCtrl,
    spi_mem_reject_addr: SpiMemRejectAddr,
    sdio_ctrl: SdioCtrl,
    redcy_sig0: RedcySig0,
    redcy_sig1: RedcySig1,
    front_end_mem_pd: FrontEndMemPd,
    retention_ctrl: RetentionCtrl,
    clkgate_force_on: ClkgateForceOn,
    mem_power_down: MemPowerDown,
    mem_power_up: MemPowerUp,
    rnd_data: RndData,
    peri_backup_config: PeriBackupConfig,
    peri_backup_apb_addr: PeriBackupApbAddr,
    peri_backup_mem_addr: PeriBackupMemAddr,
    peri_backup_int_raw: PeriBackupIntRaw,
    peri_backup_int_st: PeriBackupIntSt,
    peri_backup_int_ena: PeriBackupIntEna,
    _reserved38: [u8; 0x04],
    peri_backup_int_clr: PeriBackupIntClr,
    _reserved39: [u8; 0x0328],
    date: Date,
}
impl RegisterBlock {
    #[doc = "0x00 - APB_CTRL_SYSCLK_CONF_REG"]
    #[inline(always)]
    pub const fn sysclk_conf(&self) -> &SysclkConf {
        &self.sysclk_conf
    }
    #[doc = "0x04 - APB_CTRL_TICK_CONF_REG"]
    #[inline(always)]
    pub const fn tick_conf(&self) -> &TickConf {
        &self.tick_conf
    }
    #[doc = "0x08 - APB_CTRL_CLK_OUT_EN_REG"]
    #[inline(always)]
    pub const fn clk_out_en(&self) -> &ClkOutEn {
        &self.clk_out_en
    }
    #[doc = "0x0c - APB_CTRL_WIFI_BB_CFG_REG"]
    #[inline(always)]
    pub const fn wifi_bb_cfg(&self) -> &WifiBbCfg {
        &self.wifi_bb_cfg
    }
    #[doc = "0x10 - APB_CTRL_WIFI_BB_CFG_2_REG"]
    #[inline(always)]
    pub const fn wifi_bb_cfg_2(&self) -> &WifiBbCfg2 {
        &self.wifi_bb_cfg_2
    }
    #[doc = "0x14 - APB_CTRL_WIFI_CLK_EN_REG"]
    #[inline(always)]
    pub const fn wifi_clk_en(&self) -> &WifiClkEn {
        &self.wifi_clk_en
    }
    #[doc = "0x18 - APB_CTRL_WIFI_RST_EN_REG"]
    #[inline(always)]
    pub const fn wifi_rst_en(&self) -> &WifiRstEn {
        &self.wifi_rst_en
    }
    #[doc = "0x1c - APB_CTRL_HOST_INF_SEL_REG"]
    #[inline(always)]
    pub const fn host_inf_sel(&self) -> &HostInfSel {
        &self.host_inf_sel
    }
    #[doc = "0x20 - APB_CTRL_EXT_MEM_PMS_LOCK_REG"]
    #[inline(always)]
    pub const fn ext_mem_pms_lock(&self) -> &ExtMemPmsLock {
        &self.ext_mem_pms_lock
    }
    #[doc = "0x28 - APB_CTRL_FLASH_ACE0_ATTR_REG"]
    #[inline(always)]
    pub const fn flash_ace0_attr(&self) -> &FlashAce0Attr {
        &self.flash_ace0_attr
    }
    #[doc = "0x2c - APB_CTRL_FLASH_ACE1_ATTR_REG"]
    #[inline(always)]
    pub const fn flash_ace1_attr(&self) -> &FlashAce1Attr {
        &self.flash_ace1_attr
    }
    #[doc = "0x30 - APB_CTRL_FLASH_ACE2_ATTR_REG"]
    #[inline(always)]
    pub const fn flash_ace2_attr(&self) -> &FlashAce2Attr {
        &self.flash_ace2_attr
    }
    #[doc = "0x34 - APB_CTRL_FLASH_ACE3_ATTR_REG"]
    #[inline(always)]
    pub const fn flash_ace3_attr(&self) -> &FlashAce3Attr {
        &self.flash_ace3_attr
    }
    #[doc = "0x38 - APB_CTRL_FLASH_ACE0_ADDR_REG"]
    #[inline(always)]
    pub const fn flash_ace0_addr(&self) -> &FlashAce0Addr {
        &self.flash_ace0_addr
    }
    #[doc = "0x3c - APB_CTRL_FLASH_ACE1_ADDR_REG"]
    #[inline(always)]
    pub const fn flash_ace1_addr(&self) -> &FlashAce1Addr {
        &self.flash_ace1_addr
    }
    #[doc = "0x40 - APB_CTRL_FLASH_ACE2_ADDR_REG"]
    #[inline(always)]
    pub const fn flash_ace2_addr(&self) -> &FlashAce2Addr {
        &self.flash_ace2_addr
    }
    #[doc = "0x44 - APB_CTRL_FLASH_ACE3_ADDR_REG"]
    #[inline(always)]
    pub const fn flash_ace3_addr(&self) -> &FlashAce3Addr {
        &self.flash_ace3_addr
    }
    #[doc = "0x48 - APB_CTRL_FLASH_ACE0_SIZE_REG"]
    #[inline(always)]
    pub const fn flash_ace0_size(&self) -> &FlashAce0Size {
        &self.flash_ace0_size
    }
    #[doc = "0x4c - APB_CTRL_FLASH_ACE1_SIZE_REG"]
    #[inline(always)]
    pub const fn flash_ace1_size(&self) -> &FlashAce1Size {
        &self.flash_ace1_size
    }
    #[doc = "0x50 - APB_CTRL_FLASH_ACE2_SIZE_REG"]
    #[inline(always)]
    pub const fn flash_ace2_size(&self) -> &FlashAce2Size {
        &self.flash_ace2_size
    }
    #[doc = "0x54 - APB_CTRL_FLASH_ACE3_SIZE_REG"]
    #[inline(always)]
    pub const fn flash_ace3_size(&self) -> &FlashAce3Size {
        &self.flash_ace3_size
    }
    #[doc = "0x88 - APB_CTRL_SPI_MEM_PMS_CTRL_REG"]
    #[inline(always)]
    pub const fn spi_mem_pms_ctrl(&self) -> &SpiMemPmsCtrl {
        &self.spi_mem_pms_ctrl
    }
    #[doc = "0x8c - APB_CTRL_SPI_MEM_REJECT_ADDR_REG"]
    #[inline(always)]
    pub const fn spi_mem_reject_addr(&self) -> &SpiMemRejectAddr {
        &self.spi_mem_reject_addr
    }
    #[doc = "0x90 - APB_CTRL_SDIO_CTRL_REG"]
    #[inline(always)]
    pub const fn sdio_ctrl(&self) -> &SdioCtrl {
        &self.sdio_ctrl
    }
    #[doc = "0x94 - APB_CTRL_REDCY_SIG0_REG_REG"]
    #[inline(always)]
    pub const fn redcy_sig0(&self) -> &RedcySig0 {
        &self.redcy_sig0
    }
    #[doc = "0x98 - APB_CTRL_REDCY_SIG1_REG_REG"]
    #[inline(always)]
    pub const fn redcy_sig1(&self) -> &RedcySig1 {
        &self.redcy_sig1
    }
    #[doc = "0x9c - APB_CTRL_FRONT_END_MEM_PD_REG"]
    #[inline(always)]
    pub const fn front_end_mem_pd(&self) -> &FrontEndMemPd {
        &self.front_end_mem_pd
    }
    #[doc = "0xa0 - APB_CTRL_RETENTION_CTRL_REG"]
    #[inline(always)]
    pub const fn retention_ctrl(&self) -> &RetentionCtrl {
        &self.retention_ctrl
    }
    #[doc = "0xa4 - APB_CTRL_CLKGATE_FORCE_ON_REG"]
    #[inline(always)]
    pub const fn clkgate_force_on(&self) -> &ClkgateForceOn {
        &self.clkgate_force_on
    }
    #[doc = "0xa8 - APB_CTRL_MEM_POWER_DOWN_REG"]
    #[inline(always)]
    pub const fn mem_power_down(&self) -> &MemPowerDown {
        &self.mem_power_down
    }
    #[doc = "0xac - APB_CTRL_MEM_POWER_UP_REG"]
    #[inline(always)]
    pub const fn mem_power_up(&self) -> &MemPowerUp {
        &self.mem_power_up
    }
    #[doc = "0xb0 - APB_CTRL_RND_DATA_REG"]
    #[inline(always)]
    pub const fn rnd_data(&self) -> &RndData {
        &self.rnd_data
    }
    #[doc = "0xb4 - APB_CTRL_PERI_BACKUP_CONFIG_REG_REG"]
    #[inline(always)]
    pub const fn peri_backup_config(&self) -> &PeriBackupConfig {
        &self.peri_backup_config
    }
    #[doc = "0xb8 - APB_CTRL_PERI_BACKUP_APB_ADDR_REG_REG"]
    #[inline(always)]
    pub const fn peri_backup_apb_addr(&self) -> &PeriBackupApbAddr {
        &self.peri_backup_apb_addr
    }
    #[doc = "0xbc - APB_CTRL_PERI_BACKUP_MEM_ADDR_REG_REG"]
    #[inline(always)]
    pub const fn peri_backup_mem_addr(&self) -> &PeriBackupMemAddr {
        &self.peri_backup_mem_addr
    }
    #[doc = "0xc0 - APB_CTRL_PERI_BACKUP_INT_RAW_REG"]
    #[inline(always)]
    pub const fn peri_backup_int_raw(&self) -> &PeriBackupIntRaw {
        &self.peri_backup_int_raw
    }
    #[doc = "0xc4 - APB_CTRL_PERI_BACKUP_INT_ST_REG"]
    #[inline(always)]
    pub const fn peri_backup_int_st(&self) -> &PeriBackupIntSt {
        &self.peri_backup_int_st
    }
    #[doc = "0xc8 - APB_CTRL_PERI_BACKUP_INT_ENA_REG"]
    #[inline(always)]
    pub const fn peri_backup_int_ena(&self) -> &PeriBackupIntEna {
        &self.peri_backup_int_ena
    }
    #[doc = "0xd0 - APB_CTRL_PERI_BACKUP_INT_CLR_REG"]
    #[inline(always)]
    pub const fn peri_backup_int_clr(&self) -> &PeriBackupIntClr {
        &self.peri_backup_int_clr
    }
    #[doc = "0x3fc - APB_CTRL_DATE_REG"]
    #[inline(always)]
    pub const fn date(&self) -> &Date {
        &self.date
    }
}
#[doc = "SYSCLK_CONF (rw) register accessor: APB_CTRL_SYSCLK_CONF_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`sysclk_conf::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`sysclk_conf::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@sysclk_conf`] module"]
#[doc(alias = "SYSCLK_CONF")]
pub type SysclkConf = crate::Reg<sysclk_conf::SysclkConfSpec>;
#[doc = "APB_CTRL_SYSCLK_CONF_REG"]
pub mod sysclk_conf;
#[doc = "TICK_CONF (rw) register accessor: APB_CTRL_TICK_CONF_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`tick_conf::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tick_conf::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tick_conf`] module"]
#[doc(alias = "TICK_CONF")]
pub type TickConf = crate::Reg<tick_conf::TickConfSpec>;
#[doc = "APB_CTRL_TICK_CONF_REG"]
pub mod tick_conf;
#[doc = "CLK_OUT_EN (rw) register accessor: APB_CTRL_CLK_OUT_EN_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`clk_out_en::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`clk_out_en::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@clk_out_en`] module"]
#[doc(alias = "CLK_OUT_EN")]
pub type ClkOutEn = crate::Reg<clk_out_en::ClkOutEnSpec>;
#[doc = "APB_CTRL_CLK_OUT_EN_REG"]
pub mod clk_out_en;
#[doc = "WIFI_BB_CFG (rw) register accessor: APB_CTRL_WIFI_BB_CFG_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`wifi_bb_cfg::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wifi_bb_cfg::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wifi_bb_cfg`] module"]
#[doc(alias = "WIFI_BB_CFG")]
pub type WifiBbCfg = crate::Reg<wifi_bb_cfg::WifiBbCfgSpec>;
#[doc = "APB_CTRL_WIFI_BB_CFG_REG"]
pub mod wifi_bb_cfg;
#[doc = "WIFI_BB_CFG_2 (rw) register accessor: APB_CTRL_WIFI_BB_CFG_2_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`wifi_bb_cfg_2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wifi_bb_cfg_2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wifi_bb_cfg_2`] module"]
#[doc(alias = "WIFI_BB_CFG_2")]
pub type WifiBbCfg2 = crate::Reg<wifi_bb_cfg_2::WifiBbCfg2Spec>;
#[doc = "APB_CTRL_WIFI_BB_CFG_2_REG"]
pub mod wifi_bb_cfg_2;
#[doc = "WIFI_CLK_EN (rw) register accessor: APB_CTRL_WIFI_CLK_EN_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`wifi_clk_en::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wifi_clk_en::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wifi_clk_en`] module"]
#[doc(alias = "WIFI_CLK_EN")]
pub type WifiClkEn = crate::Reg<wifi_clk_en::WifiClkEnSpec>;
#[doc = "APB_CTRL_WIFI_CLK_EN_REG"]
pub mod wifi_clk_en;
#[doc = "WIFI_RST_EN (rw) register accessor: APB_CTRL_WIFI_RST_EN_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`wifi_rst_en::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wifi_rst_en::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wifi_rst_en`] module"]
#[doc(alias = "WIFI_RST_EN")]
pub type WifiRstEn = crate::Reg<wifi_rst_en::WifiRstEnSpec>;
#[doc = "APB_CTRL_WIFI_RST_EN_REG"]
pub mod wifi_rst_en;
#[doc = "HOST_INF_SEL (rw) register accessor: APB_CTRL_HOST_INF_SEL_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`host_inf_sel::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`host_inf_sel::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@host_inf_sel`] module"]
#[doc(alias = "HOST_INF_SEL")]
pub type HostInfSel = crate::Reg<host_inf_sel::HostInfSelSpec>;
#[doc = "APB_CTRL_HOST_INF_SEL_REG"]
pub mod host_inf_sel;
#[doc = "EXT_MEM_PMS_LOCK (rw) register accessor: APB_CTRL_EXT_MEM_PMS_LOCK_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`ext_mem_pms_lock::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ext_mem_pms_lock::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ext_mem_pms_lock`] module"]
#[doc(alias = "EXT_MEM_PMS_LOCK")]
pub type ExtMemPmsLock = crate::Reg<ext_mem_pms_lock::ExtMemPmsLockSpec>;
#[doc = "APB_CTRL_EXT_MEM_PMS_LOCK_REG"]
pub mod ext_mem_pms_lock;
#[doc = "FLASH_ACE0_ATTR (rw) register accessor: APB_CTRL_FLASH_ACE0_ATTR_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`flash_ace0_attr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`flash_ace0_attr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@flash_ace0_attr`] module"]
#[doc(alias = "FLASH_ACE0_ATTR")]
pub type FlashAce0Attr = crate::Reg<flash_ace0_attr::FlashAce0AttrSpec>;
#[doc = "APB_CTRL_FLASH_ACE0_ATTR_REG"]
pub mod flash_ace0_attr;
#[doc = "FLASH_ACE1_ATTR (rw) register accessor: APB_CTRL_FLASH_ACE1_ATTR_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`flash_ace1_attr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`flash_ace1_attr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@flash_ace1_attr`] module"]
#[doc(alias = "FLASH_ACE1_ATTR")]
pub type FlashAce1Attr = crate::Reg<flash_ace1_attr::FlashAce1AttrSpec>;
#[doc = "APB_CTRL_FLASH_ACE1_ATTR_REG"]
pub mod flash_ace1_attr;
#[doc = "FLASH_ACE2_ATTR (rw) register accessor: APB_CTRL_FLASH_ACE2_ATTR_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`flash_ace2_attr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`flash_ace2_attr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@flash_ace2_attr`] module"]
#[doc(alias = "FLASH_ACE2_ATTR")]
pub type FlashAce2Attr = crate::Reg<flash_ace2_attr::FlashAce2AttrSpec>;
#[doc = "APB_CTRL_FLASH_ACE2_ATTR_REG"]
pub mod flash_ace2_attr;
#[doc = "FLASH_ACE3_ATTR (rw) register accessor: APB_CTRL_FLASH_ACE3_ATTR_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`flash_ace3_attr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`flash_ace3_attr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@flash_ace3_attr`] module"]
#[doc(alias = "FLASH_ACE3_ATTR")]
pub type FlashAce3Attr = crate::Reg<flash_ace3_attr::FlashAce3AttrSpec>;
#[doc = "APB_CTRL_FLASH_ACE3_ATTR_REG"]
pub mod flash_ace3_attr;
#[doc = "FLASH_ACE0_ADDR (rw) register accessor: APB_CTRL_FLASH_ACE0_ADDR_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`flash_ace0_addr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`flash_ace0_addr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@flash_ace0_addr`] module"]
#[doc(alias = "FLASH_ACE0_ADDR")]
pub type FlashAce0Addr = crate::Reg<flash_ace0_addr::FlashAce0AddrSpec>;
#[doc = "APB_CTRL_FLASH_ACE0_ADDR_REG"]
pub mod flash_ace0_addr;
#[doc = "FLASH_ACE1_ADDR (rw) register accessor: APB_CTRL_FLASH_ACE1_ADDR_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`flash_ace1_addr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`flash_ace1_addr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@flash_ace1_addr`] module"]
#[doc(alias = "FLASH_ACE1_ADDR")]
pub type FlashAce1Addr = crate::Reg<flash_ace1_addr::FlashAce1AddrSpec>;
#[doc = "APB_CTRL_FLASH_ACE1_ADDR_REG"]
pub mod flash_ace1_addr;
#[doc = "FLASH_ACE2_ADDR (rw) register accessor: APB_CTRL_FLASH_ACE2_ADDR_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`flash_ace2_addr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`flash_ace2_addr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@flash_ace2_addr`] module"]
#[doc(alias = "FLASH_ACE2_ADDR")]
pub type FlashAce2Addr = crate::Reg<flash_ace2_addr::FlashAce2AddrSpec>;
#[doc = "APB_CTRL_FLASH_ACE2_ADDR_REG"]
pub mod flash_ace2_addr;
#[doc = "FLASH_ACE3_ADDR (rw) register accessor: APB_CTRL_FLASH_ACE3_ADDR_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`flash_ace3_addr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`flash_ace3_addr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@flash_ace3_addr`] module"]
#[doc(alias = "FLASH_ACE3_ADDR")]
pub type FlashAce3Addr = crate::Reg<flash_ace3_addr::FlashAce3AddrSpec>;
#[doc = "APB_CTRL_FLASH_ACE3_ADDR_REG"]
pub mod flash_ace3_addr;
#[doc = "FLASH_ACE0_SIZE (rw) register accessor: APB_CTRL_FLASH_ACE0_SIZE_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`flash_ace0_size::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`flash_ace0_size::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@flash_ace0_size`] module"]
#[doc(alias = "FLASH_ACE0_SIZE")]
pub type FlashAce0Size = crate::Reg<flash_ace0_size::FlashAce0SizeSpec>;
#[doc = "APB_CTRL_FLASH_ACE0_SIZE_REG"]
pub mod flash_ace0_size;
#[doc = "FLASH_ACE1_SIZE (rw) register accessor: APB_CTRL_FLASH_ACE1_SIZE_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`flash_ace1_size::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`flash_ace1_size::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@flash_ace1_size`] module"]
#[doc(alias = "FLASH_ACE1_SIZE")]
pub type FlashAce1Size = crate::Reg<flash_ace1_size::FlashAce1SizeSpec>;
#[doc = "APB_CTRL_FLASH_ACE1_SIZE_REG"]
pub mod flash_ace1_size;
#[doc = "FLASH_ACE2_SIZE (rw) register accessor: APB_CTRL_FLASH_ACE2_SIZE_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`flash_ace2_size::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`flash_ace2_size::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@flash_ace2_size`] module"]
#[doc(alias = "FLASH_ACE2_SIZE")]
pub type FlashAce2Size = crate::Reg<flash_ace2_size::FlashAce2SizeSpec>;
#[doc = "APB_CTRL_FLASH_ACE2_SIZE_REG"]
pub mod flash_ace2_size;
#[doc = "FLASH_ACE3_SIZE (rw) register accessor: APB_CTRL_FLASH_ACE3_SIZE_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`flash_ace3_size::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`flash_ace3_size::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@flash_ace3_size`] module"]
#[doc(alias = "FLASH_ACE3_SIZE")]
pub type FlashAce3Size = crate::Reg<flash_ace3_size::FlashAce3SizeSpec>;
#[doc = "APB_CTRL_FLASH_ACE3_SIZE_REG"]
pub mod flash_ace3_size;
#[doc = "SPI_MEM_PMS_CTRL (rw) register accessor: APB_CTRL_SPI_MEM_PMS_CTRL_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`spi_mem_pms_ctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`spi_mem_pms_ctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@spi_mem_pms_ctrl`] module"]
#[doc(alias = "SPI_MEM_PMS_CTRL")]
pub type SpiMemPmsCtrl = crate::Reg<spi_mem_pms_ctrl::SpiMemPmsCtrlSpec>;
#[doc = "APB_CTRL_SPI_MEM_PMS_CTRL_REG"]
pub mod spi_mem_pms_ctrl;
#[doc = "SPI_MEM_REJECT_ADDR (r) register accessor: APB_CTRL_SPI_MEM_REJECT_ADDR_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`spi_mem_reject_addr::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@spi_mem_reject_addr`] module"]
#[doc(alias = "SPI_MEM_REJECT_ADDR")]
pub type SpiMemRejectAddr = crate::Reg<spi_mem_reject_addr::SpiMemRejectAddrSpec>;
#[doc = "APB_CTRL_SPI_MEM_REJECT_ADDR_REG"]
pub mod spi_mem_reject_addr;
#[doc = "SDIO_CTRL (rw) register accessor: APB_CTRL_SDIO_CTRL_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`sdio_ctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`sdio_ctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@sdio_ctrl`] module"]
#[doc(alias = "SDIO_CTRL")]
pub type SdioCtrl = crate::Reg<sdio_ctrl::SdioCtrlSpec>;
#[doc = "APB_CTRL_SDIO_CTRL_REG"]
pub mod sdio_ctrl;
#[doc = "REDCY_SIG0 (rw) register accessor: APB_CTRL_REDCY_SIG0_REG_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`redcy_sig0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`redcy_sig0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@redcy_sig0`] module"]
#[doc(alias = "REDCY_SIG0")]
pub type RedcySig0 = crate::Reg<redcy_sig0::RedcySig0Spec>;
#[doc = "APB_CTRL_REDCY_SIG0_REG_REG"]
pub mod redcy_sig0;
#[doc = "REDCY_SIG1 (rw) register accessor: APB_CTRL_REDCY_SIG1_REG_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`redcy_sig1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`redcy_sig1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@redcy_sig1`] module"]
#[doc(alias = "REDCY_SIG1")]
pub type RedcySig1 = crate::Reg<redcy_sig1::RedcySig1Spec>;
#[doc = "APB_CTRL_REDCY_SIG1_REG_REG"]
pub mod redcy_sig1;
#[doc = "FRONT_END_MEM_PD (rw) register accessor: APB_CTRL_FRONT_END_MEM_PD_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`front_end_mem_pd::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`front_end_mem_pd::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@front_end_mem_pd`] module"]
#[doc(alias = "FRONT_END_MEM_PD")]
pub type FrontEndMemPd = crate::Reg<front_end_mem_pd::FrontEndMemPdSpec>;
#[doc = "APB_CTRL_FRONT_END_MEM_PD_REG"]
pub mod front_end_mem_pd;
#[doc = "RETENTION_CTRL (rw) register accessor: APB_CTRL_RETENTION_CTRL_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`retention_ctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`retention_ctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@retention_ctrl`] module"]
#[doc(alias = "RETENTION_CTRL")]
pub type RetentionCtrl = crate::Reg<retention_ctrl::RetentionCtrlSpec>;
#[doc = "APB_CTRL_RETENTION_CTRL_REG"]
pub mod retention_ctrl;
#[doc = "CLKGATE_FORCE_ON (rw) register accessor: APB_CTRL_CLKGATE_FORCE_ON_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`clkgate_force_on::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`clkgate_force_on::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@clkgate_force_on`] module"]
#[doc(alias = "CLKGATE_FORCE_ON")]
pub type ClkgateForceOn = crate::Reg<clkgate_force_on::ClkgateForceOnSpec>;
#[doc = "APB_CTRL_CLKGATE_FORCE_ON_REG"]
pub mod clkgate_force_on;
#[doc = "MEM_POWER_DOWN (rw) register accessor: APB_CTRL_MEM_POWER_DOWN_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`mem_power_down::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mem_power_down::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mem_power_down`] module"]
#[doc(alias = "MEM_POWER_DOWN")]
pub type MemPowerDown = crate::Reg<mem_power_down::MemPowerDownSpec>;
#[doc = "APB_CTRL_MEM_POWER_DOWN_REG"]
pub mod mem_power_down;
#[doc = "MEM_POWER_UP (rw) register accessor: APB_CTRL_MEM_POWER_UP_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`mem_power_up::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mem_power_up::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mem_power_up`] module"]
#[doc(alias = "MEM_POWER_UP")]
pub type MemPowerUp = crate::Reg<mem_power_up::MemPowerUpSpec>;
#[doc = "APB_CTRL_MEM_POWER_UP_REG"]
pub mod mem_power_up;
#[doc = "RND_DATA (r) register accessor: APB_CTRL_RND_DATA_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`rnd_data::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rnd_data`] module"]
#[doc(alias = "RND_DATA")]
pub type RndData = crate::Reg<rnd_data::RndDataSpec>;
#[doc = "APB_CTRL_RND_DATA_REG"]
pub mod rnd_data;
#[doc = "PERI_BACKUP_CONFIG (rw) register accessor: APB_CTRL_PERI_BACKUP_CONFIG_REG_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`peri_backup_config::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`peri_backup_config::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@peri_backup_config`] module"]
#[doc(alias = "PERI_BACKUP_CONFIG")]
pub type PeriBackupConfig = crate::Reg<peri_backup_config::PeriBackupConfigSpec>;
#[doc = "APB_CTRL_PERI_BACKUP_CONFIG_REG_REG"]
pub mod peri_backup_config;
#[doc = "PERI_BACKUP_APB_ADDR (rw) register accessor: APB_CTRL_PERI_BACKUP_APB_ADDR_REG_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`peri_backup_apb_addr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`peri_backup_apb_addr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@peri_backup_apb_addr`] module"]
#[doc(alias = "PERI_BACKUP_APB_ADDR")]
pub type PeriBackupApbAddr = crate::Reg<peri_backup_apb_addr::PeriBackupApbAddrSpec>;
#[doc = "APB_CTRL_PERI_BACKUP_APB_ADDR_REG_REG"]
pub mod peri_backup_apb_addr;
#[doc = "PERI_BACKUP_MEM_ADDR (rw) register accessor: APB_CTRL_PERI_BACKUP_MEM_ADDR_REG_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`peri_backup_mem_addr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`peri_backup_mem_addr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@peri_backup_mem_addr`] module"]
#[doc(alias = "PERI_BACKUP_MEM_ADDR")]
pub type PeriBackupMemAddr = crate::Reg<peri_backup_mem_addr::PeriBackupMemAddrSpec>;
#[doc = "APB_CTRL_PERI_BACKUP_MEM_ADDR_REG_REG"]
pub mod peri_backup_mem_addr;
#[doc = "PERI_BACKUP_INT_RAW (r) register accessor: APB_CTRL_PERI_BACKUP_INT_RAW_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`peri_backup_int_raw::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@peri_backup_int_raw`] module"]
#[doc(alias = "PERI_BACKUP_INT_RAW")]
pub type PeriBackupIntRaw = crate::Reg<peri_backup_int_raw::PeriBackupIntRawSpec>;
#[doc = "APB_CTRL_PERI_BACKUP_INT_RAW_REG"]
pub mod peri_backup_int_raw;
#[doc = "PERI_BACKUP_INT_ST (r) register accessor: APB_CTRL_PERI_BACKUP_INT_ST_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`peri_backup_int_st::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@peri_backup_int_st`] module"]
#[doc(alias = "PERI_BACKUP_INT_ST")]
pub type PeriBackupIntSt = crate::Reg<peri_backup_int_st::PeriBackupIntStSpec>;
#[doc = "APB_CTRL_PERI_BACKUP_INT_ST_REG"]
pub mod peri_backup_int_st;
#[doc = "PERI_BACKUP_INT_ENA (rw) register accessor: APB_CTRL_PERI_BACKUP_INT_ENA_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`peri_backup_int_ena::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`peri_backup_int_ena::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@peri_backup_int_ena`] module"]
#[doc(alias = "PERI_BACKUP_INT_ENA")]
pub type PeriBackupIntEna = crate::Reg<peri_backup_int_ena::PeriBackupIntEnaSpec>;
#[doc = "APB_CTRL_PERI_BACKUP_INT_ENA_REG"]
pub mod peri_backup_int_ena;
#[doc = "PERI_BACKUP_INT_CLR (w) register accessor: APB_CTRL_PERI_BACKUP_INT_CLR_REG\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`peri_backup_int_clr::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@peri_backup_int_clr`] module"]
#[doc(alias = "PERI_BACKUP_INT_CLR")]
pub type PeriBackupIntClr = crate::Reg<peri_backup_int_clr::PeriBackupIntClrSpec>;
#[doc = "APB_CTRL_PERI_BACKUP_INT_CLR_REG"]
pub mod peri_backup_int_clr;
#[doc = "DATE (rw) register accessor: APB_CTRL_DATE_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`date::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`date::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@date`] module"]
#[doc(alias = "DATE")]
pub type Date = crate::Reg<date::DateSpec>;
#[doc = "APB_CTRL_DATE_REG"]
pub mod date;
