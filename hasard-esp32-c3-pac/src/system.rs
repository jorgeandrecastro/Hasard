#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    cpu_peri_clk_en: CpuPeriClkEn,
    cpu_peri_rst_en: CpuPeriRstEn,
    cpu_per_conf: CpuPerConf,
    mem_pd_mask: MemPdMask,
    perip_clk_en0: PeripClkEn0,
    perip_clk_en1: PeripClkEn1,
    perip_rst_en0: PeripRstEn0,
    perip_rst_en1: PeripRstEn1,
    bt_lpck_div_int: BtLpckDivInt,
    bt_lpck_div_frac: BtLpckDivFrac,
    cpu_intr_from_cpu_0: CpuIntrFromCpu0,
    cpu_intr_from_cpu_1: CpuIntrFromCpu1,
    cpu_intr_from_cpu_2: CpuIntrFromCpu2,
    cpu_intr_from_cpu_3: CpuIntrFromCpu3,
    rsa_pd_ctrl: RsaPdCtrl,
    edma_ctrl: EdmaCtrl,
    cache_control: CacheControl,
    external_device_encrypt_decrypt_control: ExternalDeviceEncryptDecryptControl,
    rtc_fastmem_config: RtcFastmemConfig,
    rtc_fastmem_crc: RtcFastmemCrc,
    redundant_eco_ctrl: RedundantEcoCtrl,
    clock_gate: ClockGate,
    sysclk_conf: SysclkConf,
    mem_pvt: MemPvt,
    comb_pvt_lvt_conf: CombPvtLvtConf,
    comb_pvt_nvt_conf: CombPvtNvtConf,
    comb_pvt_hvt_conf: CombPvtHvtConf,
    comb_pvt_err_lvt_site0: CombPvtErrLvtSite0,
    comb_pvt_err_nvt_site0: CombPvtErrNvtSite0,
    comb_pvt_err_hvt_site0: CombPvtErrHvtSite0,
    comb_pvt_err_lvt_site1: CombPvtErrLvtSite1,
    comb_pvt_err_nvt_site1: CombPvtErrNvtSite1,
    comb_pvt_err_hvt_site1: CombPvtErrHvtSite1,
    comb_pvt_err_lvt_site2: CombPvtErrLvtSite2,
    comb_pvt_err_nvt_site2: CombPvtErrNvtSite2,
    comb_pvt_err_hvt_site2: CombPvtErrHvtSite2,
    comb_pvt_err_lvt_site3: CombPvtErrLvtSite3,
    comb_pvt_err_nvt_site3: CombPvtErrNvtSite3,
    comb_pvt_err_hvt_site3: CombPvtErrHvtSite3,
    _reserved39: [u8; 0x0f60],
    system_reg_date: SystemRegDate,
}
impl RegisterBlock {
    #[doc = "0x00 - cpu_peripheral clock gating register"]
    #[inline(always)]
    pub const fn cpu_peri_clk_en(&self) -> &CpuPeriClkEn {
        &self.cpu_peri_clk_en
    }
    #[doc = "0x04 - cpu_peripheral reset register"]
    #[inline(always)]
    pub const fn cpu_peri_rst_en(&self) -> &CpuPeriRstEn {
        &self.cpu_peri_rst_en
    }
    #[doc = "0x08 - cpu clock config register"]
    #[inline(always)]
    pub const fn cpu_per_conf(&self) -> &CpuPerConf {
        &self.cpu_per_conf
    }
    #[doc = "0x0c - memory power down mask register"]
    #[inline(always)]
    pub const fn mem_pd_mask(&self) -> &MemPdMask {
        &self.mem_pd_mask
    }
    #[doc = "0x10 - peripheral clock gating register"]
    #[inline(always)]
    pub const fn perip_clk_en0(&self) -> &PeripClkEn0 {
        &self.perip_clk_en0
    }
    #[doc = "0x14 - peripheral clock gating register"]
    #[inline(always)]
    pub const fn perip_clk_en1(&self) -> &PeripClkEn1 {
        &self.perip_clk_en1
    }
    #[doc = "0x18 - reserved"]
    #[inline(always)]
    pub const fn perip_rst_en0(&self) -> &PeripRstEn0 {
        &self.perip_rst_en0
    }
    #[doc = "0x1c - peripheral reset register"]
    #[inline(always)]
    pub const fn perip_rst_en1(&self) -> &PeripRstEn1 {
        &self.perip_rst_en1
    }
    #[doc = "0x20 - clock config register"]
    #[inline(always)]
    pub const fn bt_lpck_div_int(&self) -> &BtLpckDivInt {
        &self.bt_lpck_div_int
    }
    #[doc = "0x24 - clock config register"]
    #[inline(always)]
    pub const fn bt_lpck_div_frac(&self) -> &BtLpckDivFrac {
        &self.bt_lpck_div_frac
    }
    #[doc = "0x28 - interrupt generate register"]
    #[inline(always)]
    pub const fn cpu_intr_from_cpu_0(&self) -> &CpuIntrFromCpu0 {
        &self.cpu_intr_from_cpu_0
    }
    #[doc = "0x2c - interrupt generate register"]
    #[inline(always)]
    pub const fn cpu_intr_from_cpu_1(&self) -> &CpuIntrFromCpu1 {
        &self.cpu_intr_from_cpu_1
    }
    #[doc = "0x30 - interrupt generate register"]
    #[inline(always)]
    pub const fn cpu_intr_from_cpu_2(&self) -> &CpuIntrFromCpu2 {
        &self.cpu_intr_from_cpu_2
    }
    #[doc = "0x34 - interrupt generate register"]
    #[inline(always)]
    pub const fn cpu_intr_from_cpu_3(&self) -> &CpuIntrFromCpu3 {
        &self.cpu_intr_from_cpu_3
    }
    #[doc = "0x38 - rsa memory power control register"]
    #[inline(always)]
    pub const fn rsa_pd_ctrl(&self) -> &RsaPdCtrl {
        &self.rsa_pd_ctrl
    }
    #[doc = "0x3c - EDMA clock and reset register"]
    #[inline(always)]
    pub const fn edma_ctrl(&self) -> &EdmaCtrl {
        &self.edma_ctrl
    }
    #[doc = "0x40 - cache control register"]
    #[inline(always)]
    pub const fn cache_control(&self) -> &CacheControl {
        &self.cache_control
    }
    #[doc = "0x44 - SYSTEM_EXTERNAL_DEVICE_ENCRYPT_DECRYPT_CONTROL_REG"]
    #[inline(always)]
    pub const fn external_device_encrypt_decrypt_control(&self) -> &ExternalDeviceEncryptDecryptControl {
        &self.external_device_encrypt_decrypt_control
    }
    #[doc = "0x48 - fast memory config register"]
    #[inline(always)]
    pub const fn rtc_fastmem_config(&self) -> &RtcFastmemConfig {
        &self.rtc_fastmem_config
    }
    #[doc = "0x4c - reserved"]
    #[inline(always)]
    pub const fn rtc_fastmem_crc(&self) -> &RtcFastmemCrc {
        &self.rtc_fastmem_crc
    }
    #[doc = "0x50 - eco register"]
    #[inline(always)]
    pub const fn redundant_eco_ctrl(&self) -> &RedundantEcoCtrl {
        &self.redundant_eco_ctrl
    }
    #[doc = "0x54 - clock gating register"]
    #[inline(always)]
    pub const fn clock_gate(&self) -> &ClockGate {
        &self.clock_gate
    }
    #[doc = "0x58 - system clock config register"]
    #[inline(always)]
    pub const fn sysclk_conf(&self) -> &SysclkConf {
        &self.sysclk_conf
    }
    #[doc = "0x5c - mem pvt register"]
    #[inline(always)]
    pub const fn mem_pvt(&self) -> &MemPvt {
        &self.mem_pvt
    }
    #[doc = "0x60 - mem pvt register"]
    #[inline(always)]
    pub const fn comb_pvt_lvt_conf(&self) -> &CombPvtLvtConf {
        &self.comb_pvt_lvt_conf
    }
    #[doc = "0x64 - mem pvt register"]
    #[inline(always)]
    pub const fn comb_pvt_nvt_conf(&self) -> &CombPvtNvtConf {
        &self.comb_pvt_nvt_conf
    }
    #[doc = "0x68 - mem pvt register"]
    #[inline(always)]
    pub const fn comb_pvt_hvt_conf(&self) -> &CombPvtHvtConf {
        &self.comb_pvt_hvt_conf
    }
    #[doc = "0x6c - mem pvt register"]
    #[inline(always)]
    pub const fn comb_pvt_err_lvt_site0(&self) -> &CombPvtErrLvtSite0 {
        &self.comb_pvt_err_lvt_site0
    }
    #[doc = "0x70 - mem pvt register"]
    #[inline(always)]
    pub const fn comb_pvt_err_nvt_site0(&self) -> &CombPvtErrNvtSite0 {
        &self.comb_pvt_err_nvt_site0
    }
    #[doc = "0x74 - mem pvt register"]
    #[inline(always)]
    pub const fn comb_pvt_err_hvt_site0(&self) -> &CombPvtErrHvtSite0 {
        &self.comb_pvt_err_hvt_site0
    }
    #[doc = "0x78 - mem pvt register"]
    #[inline(always)]
    pub const fn comb_pvt_err_lvt_site1(&self) -> &CombPvtErrLvtSite1 {
        &self.comb_pvt_err_lvt_site1
    }
    #[doc = "0x7c - mem pvt register"]
    #[inline(always)]
    pub const fn comb_pvt_err_nvt_site1(&self) -> &CombPvtErrNvtSite1 {
        &self.comb_pvt_err_nvt_site1
    }
    #[doc = "0x80 - mem pvt register"]
    #[inline(always)]
    pub const fn comb_pvt_err_hvt_site1(&self) -> &CombPvtErrHvtSite1 {
        &self.comb_pvt_err_hvt_site1
    }
    #[doc = "0x84 - mem pvt register"]
    #[inline(always)]
    pub const fn comb_pvt_err_lvt_site2(&self) -> &CombPvtErrLvtSite2 {
        &self.comb_pvt_err_lvt_site2
    }
    #[doc = "0x88 - mem pvt register"]
    #[inline(always)]
    pub const fn comb_pvt_err_nvt_site2(&self) -> &CombPvtErrNvtSite2 {
        &self.comb_pvt_err_nvt_site2
    }
    #[doc = "0x8c - mem pvt register"]
    #[inline(always)]
    pub const fn comb_pvt_err_hvt_site2(&self) -> &CombPvtErrHvtSite2 {
        &self.comb_pvt_err_hvt_site2
    }
    #[doc = "0x90 - mem pvt register"]
    #[inline(always)]
    pub const fn comb_pvt_err_lvt_site3(&self) -> &CombPvtErrLvtSite3 {
        &self.comb_pvt_err_lvt_site3
    }
    #[doc = "0x94 - mem pvt register"]
    #[inline(always)]
    pub const fn comb_pvt_err_nvt_site3(&self) -> &CombPvtErrNvtSite3 {
        &self.comb_pvt_err_nvt_site3
    }
    #[doc = "0x98 - mem pvt register"]
    #[inline(always)]
    pub const fn comb_pvt_err_hvt_site3(&self) -> &CombPvtErrHvtSite3 {
        &self.comb_pvt_err_hvt_site3
    }
    #[doc = "0xffc - Version register"]
    #[inline(always)]
    pub const fn system_reg_date(&self) -> &SystemRegDate {
        &self.system_reg_date
    }
}
#[doc = "CPU_PERI_CLK_EN (rw) register accessor: cpu_peripheral clock gating register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_peri_clk_en::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_peri_clk_en::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cpu_peri_clk_en`] module"]
#[doc(alias = "CPU_PERI_CLK_EN")]
pub type CpuPeriClkEn = crate::Reg<cpu_peri_clk_en::CpuPeriClkEnSpec>;
#[doc = "cpu_peripheral clock gating register"]
pub mod cpu_peri_clk_en;
#[doc = "CPU_PERI_RST_EN (rw) register accessor: cpu_peripheral reset register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_peri_rst_en::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_peri_rst_en::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cpu_peri_rst_en`] module"]
#[doc(alias = "CPU_PERI_RST_EN")]
pub type CpuPeriRstEn = crate::Reg<cpu_peri_rst_en::CpuPeriRstEnSpec>;
#[doc = "cpu_peripheral reset register"]
pub mod cpu_peri_rst_en;
#[doc = "CPU_PER_CONF (rw) register accessor: cpu clock config register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_per_conf::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_per_conf::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cpu_per_conf`] module"]
#[doc(alias = "CPU_PER_CONF")]
pub type CpuPerConf = crate::Reg<cpu_per_conf::CpuPerConfSpec>;
#[doc = "cpu clock config register"]
pub mod cpu_per_conf;
#[doc = "MEM_PD_MASK (rw) register accessor: memory power down mask register\n\nYou can [`read`](crate::Reg::read) this register and get [`mem_pd_mask::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mem_pd_mask::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mem_pd_mask`] module"]
#[doc(alias = "MEM_PD_MASK")]
pub type MemPdMask = crate::Reg<mem_pd_mask::MemPdMaskSpec>;
#[doc = "memory power down mask register"]
pub mod mem_pd_mask;
#[doc = "PERIP_CLK_EN0 (rw) register accessor: peripheral clock gating register\n\nYou can [`read`](crate::Reg::read) this register and get [`perip_clk_en0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`perip_clk_en0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@perip_clk_en0`] module"]
#[doc(alias = "PERIP_CLK_EN0")]
pub type PeripClkEn0 = crate::Reg<perip_clk_en0::PeripClkEn0Spec>;
#[doc = "peripheral clock gating register"]
pub mod perip_clk_en0;
#[doc = "PERIP_CLK_EN1 (rw) register accessor: peripheral clock gating register\n\nYou can [`read`](crate::Reg::read) this register and get [`perip_clk_en1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`perip_clk_en1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@perip_clk_en1`] module"]
#[doc(alias = "PERIP_CLK_EN1")]
pub type PeripClkEn1 = crate::Reg<perip_clk_en1::PeripClkEn1Spec>;
#[doc = "peripheral clock gating register"]
pub mod perip_clk_en1;
#[doc = "PERIP_RST_EN0 (rw) register accessor: reserved\n\nYou can [`read`](crate::Reg::read) this register and get [`perip_rst_en0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`perip_rst_en0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@perip_rst_en0`] module"]
#[doc(alias = "PERIP_RST_EN0")]
pub type PeripRstEn0 = crate::Reg<perip_rst_en0::PeripRstEn0Spec>;
#[doc = "reserved"]
pub mod perip_rst_en0;
#[doc = "PERIP_RST_EN1 (rw) register accessor: peripheral reset register\n\nYou can [`read`](crate::Reg::read) this register and get [`perip_rst_en1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`perip_rst_en1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@perip_rst_en1`] module"]
#[doc(alias = "PERIP_RST_EN1")]
pub type PeripRstEn1 = crate::Reg<perip_rst_en1::PeripRstEn1Spec>;
#[doc = "peripheral reset register"]
pub mod perip_rst_en1;
#[doc = "BT_LPCK_DIV_INT (rw) register accessor: clock config register\n\nYou can [`read`](crate::Reg::read) this register and get [`bt_lpck_div_int::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bt_lpck_div_int::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@bt_lpck_div_int`] module"]
#[doc(alias = "BT_LPCK_DIV_INT")]
pub type BtLpckDivInt = crate::Reg<bt_lpck_div_int::BtLpckDivIntSpec>;
#[doc = "clock config register"]
pub mod bt_lpck_div_int;
#[doc = "BT_LPCK_DIV_FRAC (rw) register accessor: clock config register\n\nYou can [`read`](crate::Reg::read) this register and get [`bt_lpck_div_frac::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bt_lpck_div_frac::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@bt_lpck_div_frac`] module"]
#[doc(alias = "BT_LPCK_DIV_FRAC")]
pub type BtLpckDivFrac = crate::Reg<bt_lpck_div_frac::BtLpckDivFracSpec>;
#[doc = "clock config register"]
pub mod bt_lpck_div_frac;
#[doc = "CPU_INTR_FROM_CPU_0 (rw) register accessor: interrupt generate register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_intr_from_cpu_0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_intr_from_cpu_0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cpu_intr_from_cpu_0`] module"]
#[doc(alias = "CPU_INTR_FROM_CPU_0")]
pub type CpuIntrFromCpu0 = crate::Reg<cpu_intr_from_cpu_0::CpuIntrFromCpu0Spec>;
#[doc = "interrupt generate register"]
pub mod cpu_intr_from_cpu_0;
#[doc = "CPU_INTR_FROM_CPU_1 (rw) register accessor: interrupt generate register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_intr_from_cpu_1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_intr_from_cpu_1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cpu_intr_from_cpu_1`] module"]
#[doc(alias = "CPU_INTR_FROM_CPU_1")]
pub type CpuIntrFromCpu1 = crate::Reg<cpu_intr_from_cpu_1::CpuIntrFromCpu1Spec>;
#[doc = "interrupt generate register"]
pub mod cpu_intr_from_cpu_1;
#[doc = "CPU_INTR_FROM_CPU_2 (rw) register accessor: interrupt generate register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_intr_from_cpu_2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_intr_from_cpu_2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cpu_intr_from_cpu_2`] module"]
#[doc(alias = "CPU_INTR_FROM_CPU_2")]
pub type CpuIntrFromCpu2 = crate::Reg<cpu_intr_from_cpu_2::CpuIntrFromCpu2Spec>;
#[doc = "interrupt generate register"]
pub mod cpu_intr_from_cpu_2;
#[doc = "CPU_INTR_FROM_CPU_3 (rw) register accessor: interrupt generate register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_intr_from_cpu_3::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_intr_from_cpu_3::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cpu_intr_from_cpu_3`] module"]
#[doc(alias = "CPU_INTR_FROM_CPU_3")]
pub type CpuIntrFromCpu3 = crate::Reg<cpu_intr_from_cpu_3::CpuIntrFromCpu3Spec>;
#[doc = "interrupt generate register"]
pub mod cpu_intr_from_cpu_3;
#[doc = "RSA_PD_CTRL (rw) register accessor: rsa memory power control register\n\nYou can [`read`](crate::Reg::read) this register and get [`rsa_pd_ctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rsa_pd_ctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rsa_pd_ctrl`] module"]
#[doc(alias = "RSA_PD_CTRL")]
pub type RsaPdCtrl = crate::Reg<rsa_pd_ctrl::RsaPdCtrlSpec>;
#[doc = "rsa memory power control register"]
pub mod rsa_pd_ctrl;
#[doc = "EDMA_CTRL (rw) register accessor: EDMA clock and reset register\n\nYou can [`read`](crate::Reg::read) this register and get [`edma_ctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`edma_ctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@edma_ctrl`] module"]
#[doc(alias = "EDMA_CTRL")]
pub type EdmaCtrl = crate::Reg<edma_ctrl::EdmaCtrlSpec>;
#[doc = "EDMA clock and reset register"]
pub mod edma_ctrl;
#[doc = "CACHE_CONTROL (rw) register accessor: cache control register\n\nYou can [`read`](crate::Reg::read) this register and get [`cache_control::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cache_control::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cache_control`] module"]
#[doc(alias = "CACHE_CONTROL")]
pub type CacheControl = crate::Reg<cache_control::CacheControlSpec>;
#[doc = "cache control register"]
pub mod cache_control;
#[doc = "EXTERNAL_DEVICE_ENCRYPT_DECRYPT_CONTROL (rw) register accessor: SYSTEM_EXTERNAL_DEVICE_ENCRYPT_DECRYPT_CONTROL_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`external_device_encrypt_decrypt_control::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`external_device_encrypt_decrypt_control::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@external_device_encrypt_decrypt_control`] module"]
#[doc(alias = "EXTERNAL_DEVICE_ENCRYPT_DECRYPT_CONTROL")]
pub type ExternalDeviceEncryptDecryptControl =
    crate::Reg<external_device_encrypt_decrypt_control::ExternalDeviceEncryptDecryptControlSpec>;
#[doc = "SYSTEM_EXTERNAL_DEVICE_ENCRYPT_DECRYPT_CONTROL_REG"]
pub mod external_device_encrypt_decrypt_control;
#[doc = "RTC_FASTMEM_CONFIG (rw) register accessor: fast memory config register\n\nYou can [`read`](crate::Reg::read) this register and get [`rtc_fastmem_config::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rtc_fastmem_config::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rtc_fastmem_config`] module"]
#[doc(alias = "RTC_FASTMEM_CONFIG")]
pub type RtcFastmemConfig = crate::Reg<rtc_fastmem_config::RtcFastmemConfigSpec>;
#[doc = "fast memory config register"]
pub mod rtc_fastmem_config;
#[doc = "RTC_FASTMEM_CRC (r) register accessor: reserved\n\nYou can [`read`](crate::Reg::read) this register and get [`rtc_fastmem_crc::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rtc_fastmem_crc`] module"]
#[doc(alias = "RTC_FASTMEM_CRC")]
pub type RtcFastmemCrc = crate::Reg<rtc_fastmem_crc::RtcFastmemCrcSpec>;
#[doc = "reserved"]
pub mod rtc_fastmem_crc;
#[doc = "REDUNDANT_ECO_CTRL (rw) register accessor: eco register\n\nYou can [`read`](crate::Reg::read) this register and get [`redundant_eco_ctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`redundant_eco_ctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@redundant_eco_ctrl`] module"]
#[doc(alias = "REDUNDANT_ECO_CTRL")]
pub type RedundantEcoCtrl = crate::Reg<redundant_eco_ctrl::RedundantEcoCtrlSpec>;
#[doc = "eco register"]
pub mod redundant_eco_ctrl;
#[doc = "CLOCK_GATE (rw) register accessor: clock gating register\n\nYou can [`read`](crate::Reg::read) this register and get [`clock_gate::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`clock_gate::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@clock_gate`] module"]
#[doc(alias = "CLOCK_GATE")]
pub type ClockGate = crate::Reg<clock_gate::ClockGateSpec>;
#[doc = "clock gating register"]
pub mod clock_gate;
#[doc = "SYSCLK_CONF (rw) register accessor: system clock config register\n\nYou can [`read`](crate::Reg::read) this register and get [`sysclk_conf::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`sysclk_conf::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@sysclk_conf`] module"]
#[doc(alias = "SYSCLK_CONF")]
pub type SysclkConf = crate::Reg<sysclk_conf::SysclkConfSpec>;
#[doc = "system clock config register"]
pub mod sysclk_conf;
#[doc = "MEM_PVT (rw) register accessor: mem pvt register\n\nYou can [`read`](crate::Reg::read) this register and get [`mem_pvt::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mem_pvt::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mem_pvt`] module"]
#[doc(alias = "MEM_PVT")]
pub type MemPvt = crate::Reg<mem_pvt::MemPvtSpec>;
#[doc = "mem pvt register"]
pub mod mem_pvt;
#[doc = "COMB_PVT_LVT_CONF (rw) register accessor: mem pvt register\n\nYou can [`read`](crate::Reg::read) this register and get [`comb_pvt_lvt_conf::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`comb_pvt_lvt_conf::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@comb_pvt_lvt_conf`] module"]
#[doc(alias = "COMB_PVT_LVT_CONF")]
pub type CombPvtLvtConf = crate::Reg<comb_pvt_lvt_conf::CombPvtLvtConfSpec>;
#[doc = "mem pvt register"]
pub mod comb_pvt_lvt_conf;
#[doc = "COMB_PVT_NVT_CONF (rw) register accessor: mem pvt register\n\nYou can [`read`](crate::Reg::read) this register and get [`comb_pvt_nvt_conf::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`comb_pvt_nvt_conf::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@comb_pvt_nvt_conf`] module"]
#[doc(alias = "COMB_PVT_NVT_CONF")]
pub type CombPvtNvtConf = crate::Reg<comb_pvt_nvt_conf::CombPvtNvtConfSpec>;
#[doc = "mem pvt register"]
pub mod comb_pvt_nvt_conf;
#[doc = "COMB_PVT_HVT_CONF (rw) register accessor: mem pvt register\n\nYou can [`read`](crate::Reg::read) this register and get [`comb_pvt_hvt_conf::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`comb_pvt_hvt_conf::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@comb_pvt_hvt_conf`] module"]
#[doc(alias = "COMB_PVT_HVT_CONF")]
pub type CombPvtHvtConf = crate::Reg<comb_pvt_hvt_conf::CombPvtHvtConfSpec>;
#[doc = "mem pvt register"]
pub mod comb_pvt_hvt_conf;
#[doc = "COMB_PVT_ERR_LVT_SITE0 (r) register accessor: mem pvt register\n\nYou can [`read`](crate::Reg::read) this register and get [`comb_pvt_err_lvt_site0::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@comb_pvt_err_lvt_site0`] module"]
#[doc(alias = "COMB_PVT_ERR_LVT_SITE0")]
pub type CombPvtErrLvtSite0 = crate::Reg<comb_pvt_err_lvt_site0::CombPvtErrLvtSite0Spec>;
#[doc = "mem pvt register"]
pub mod comb_pvt_err_lvt_site0;
#[doc = "COMB_PVT_ERR_NVT_SITE0 (r) register accessor: mem pvt register\n\nYou can [`read`](crate::Reg::read) this register and get [`comb_pvt_err_nvt_site0::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@comb_pvt_err_nvt_site0`] module"]
#[doc(alias = "COMB_PVT_ERR_NVT_SITE0")]
pub type CombPvtErrNvtSite0 = crate::Reg<comb_pvt_err_nvt_site0::CombPvtErrNvtSite0Spec>;
#[doc = "mem pvt register"]
pub mod comb_pvt_err_nvt_site0;
#[doc = "COMB_PVT_ERR_HVT_SITE0 (r) register accessor: mem pvt register\n\nYou can [`read`](crate::Reg::read) this register and get [`comb_pvt_err_hvt_site0::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@comb_pvt_err_hvt_site0`] module"]
#[doc(alias = "COMB_PVT_ERR_HVT_SITE0")]
pub type CombPvtErrHvtSite0 = crate::Reg<comb_pvt_err_hvt_site0::CombPvtErrHvtSite0Spec>;
#[doc = "mem pvt register"]
pub mod comb_pvt_err_hvt_site0;
#[doc = "COMB_PVT_ERR_LVT_SITE1 (r) register accessor: mem pvt register\n\nYou can [`read`](crate::Reg::read) this register and get [`comb_pvt_err_lvt_site1::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@comb_pvt_err_lvt_site1`] module"]
#[doc(alias = "COMB_PVT_ERR_LVT_SITE1")]
pub type CombPvtErrLvtSite1 = crate::Reg<comb_pvt_err_lvt_site1::CombPvtErrLvtSite1Spec>;
#[doc = "mem pvt register"]
pub mod comb_pvt_err_lvt_site1;
#[doc = "COMB_PVT_ERR_NVT_SITE1 (r) register accessor: mem pvt register\n\nYou can [`read`](crate::Reg::read) this register and get [`comb_pvt_err_nvt_site1::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@comb_pvt_err_nvt_site1`] module"]
#[doc(alias = "COMB_PVT_ERR_NVT_SITE1")]
pub type CombPvtErrNvtSite1 = crate::Reg<comb_pvt_err_nvt_site1::CombPvtErrNvtSite1Spec>;
#[doc = "mem pvt register"]
pub mod comb_pvt_err_nvt_site1;
#[doc = "COMB_PVT_ERR_HVT_SITE1 (r) register accessor: mem pvt register\n\nYou can [`read`](crate::Reg::read) this register and get [`comb_pvt_err_hvt_site1::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@comb_pvt_err_hvt_site1`] module"]
#[doc(alias = "COMB_PVT_ERR_HVT_SITE1")]
pub type CombPvtErrHvtSite1 = crate::Reg<comb_pvt_err_hvt_site1::CombPvtErrHvtSite1Spec>;
#[doc = "mem pvt register"]
pub mod comb_pvt_err_hvt_site1;
#[doc = "COMB_PVT_ERR_LVT_SITE2 (r) register accessor: mem pvt register\n\nYou can [`read`](crate::Reg::read) this register and get [`comb_pvt_err_lvt_site2::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@comb_pvt_err_lvt_site2`] module"]
#[doc(alias = "COMB_PVT_ERR_LVT_SITE2")]
pub type CombPvtErrLvtSite2 = crate::Reg<comb_pvt_err_lvt_site2::CombPvtErrLvtSite2Spec>;
#[doc = "mem pvt register"]
pub mod comb_pvt_err_lvt_site2;
#[doc = "COMB_PVT_ERR_NVT_SITE2 (r) register accessor: mem pvt register\n\nYou can [`read`](crate::Reg::read) this register and get [`comb_pvt_err_nvt_site2::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@comb_pvt_err_nvt_site2`] module"]
#[doc(alias = "COMB_PVT_ERR_NVT_SITE2")]
pub type CombPvtErrNvtSite2 = crate::Reg<comb_pvt_err_nvt_site2::CombPvtErrNvtSite2Spec>;
#[doc = "mem pvt register"]
pub mod comb_pvt_err_nvt_site2;
#[doc = "COMB_PVT_ERR_HVT_SITE2 (r) register accessor: mem pvt register\n\nYou can [`read`](crate::Reg::read) this register and get [`comb_pvt_err_hvt_site2::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@comb_pvt_err_hvt_site2`] module"]
#[doc(alias = "COMB_PVT_ERR_HVT_SITE2")]
pub type CombPvtErrHvtSite2 = crate::Reg<comb_pvt_err_hvt_site2::CombPvtErrHvtSite2Spec>;
#[doc = "mem pvt register"]
pub mod comb_pvt_err_hvt_site2;
#[doc = "COMB_PVT_ERR_LVT_SITE3 (r) register accessor: mem pvt register\n\nYou can [`read`](crate::Reg::read) this register and get [`comb_pvt_err_lvt_site3::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@comb_pvt_err_lvt_site3`] module"]
#[doc(alias = "COMB_PVT_ERR_LVT_SITE3")]
pub type CombPvtErrLvtSite3 = crate::Reg<comb_pvt_err_lvt_site3::CombPvtErrLvtSite3Spec>;
#[doc = "mem pvt register"]
pub mod comb_pvt_err_lvt_site3;
#[doc = "COMB_PVT_ERR_NVT_SITE3 (r) register accessor: mem pvt register\n\nYou can [`read`](crate::Reg::read) this register and get [`comb_pvt_err_nvt_site3::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@comb_pvt_err_nvt_site3`] module"]
#[doc(alias = "COMB_PVT_ERR_NVT_SITE3")]
pub type CombPvtErrNvtSite3 = crate::Reg<comb_pvt_err_nvt_site3::CombPvtErrNvtSite3Spec>;
#[doc = "mem pvt register"]
pub mod comb_pvt_err_nvt_site3;
#[doc = "COMB_PVT_ERR_HVT_SITE3 (r) register accessor: mem pvt register\n\nYou can [`read`](crate::Reg::read) this register and get [`comb_pvt_err_hvt_site3::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@comb_pvt_err_hvt_site3`] module"]
#[doc(alias = "COMB_PVT_ERR_HVT_SITE3")]
pub type CombPvtErrHvtSite3 = crate::Reg<comb_pvt_err_hvt_site3::CombPvtErrHvtSite3Spec>;
#[doc = "mem pvt register"]
pub mod comb_pvt_err_hvt_site3;
#[doc = "SYSTEM_REG_DATE (rw) register accessor: Version register\n\nYou can [`read`](crate::Reg::read) this register and get [`system_reg_date::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`system_reg_date::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@system_reg_date`] module"]
#[doc(alias = "SYSTEM_REG_DATE")]
pub type SystemRegDate = crate::Reg<system_reg_date::SystemRegDateSpec>;
#[doc = "Version register"]
pub mod system_reg_date;
