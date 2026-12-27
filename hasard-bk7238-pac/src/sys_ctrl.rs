#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    chip_id: ChipId,
    _reserved1: [u8; 0x08],
    clk_gating: ClkGating,
    reset: Reset,
    _reserved3: [u8; 0x08],
    flash_delay: FlashDelay,
    modem_subchip_reset_req: ModemSubchipResetReq,
    mac_subsys_reset_req: MacSubsysResetReq,
    usb_subsys_reset_req: UsbSubsysResetReq,
    dsp_subsys_reset_req: DspSubsysResetReq,
    modem_core_reset_phy_hclk: ModemCoreResetPhyHclk,
    debug13: Debug13,
    debug14_modem_bank: Debug14ModemBank,
    debug15_mac_bank: Debug15MacBank,
    analog_spi: AnalogSpi,
    _reserved13: [u8; 0x14],
    analog_ctrl0: AnalogCtrl0,
    analog_ctrl1: AnalogCtrl1,
    analog_ctrl2: AnalogCtrl2,
    analog_ctrl3: AnalogCtrl3,
    analog_ctrl4: AnalogCtrl4,
    analog_ctrl5: AnalogCtrl5,
    analog_ctrl6: AnalogCtrl6,
    efuse_ctrl: EfuseCtrl,
    efuse_optr: EfuseOptr,
    dma_prio_val: DmaPrioVal,
    ble_subsys_reset_req: BleSubsysResetReq,
    analog_state: AnalogState,
    _reserved25: [u8; 0x78],
    low_pwr_clk: LowPwrClk,
    sleep: Sleep,
    digtal_vdd: DigtalVdd,
    pwr_mac_modem: PwrMacModem,
    dsp_pwr: DspPwr,
    usb_pwr: UsbPwr,
    pmu_status: PmuStatus,
    rosc_timer: RoscTimer,
    gpio_wakeup_en: GpioWakeupEn,
    gpio_wakeup_type: GpioWakeupType,
    gpio_wakeup_int_status: GpioWakeupIntStatus,
    block_en_cfg: BlockEnCfg,
    bias: Bias,
    rosc_cal: RoscCal,
    gpio_wakeup_type_select: GpioWakeupTypeSelect,
    block_en_mux: BlockEnMux,
    rosc_timer_h: RoscTimerH,
    _reserved42: [u8; 0x0c],
    sw_retention: SwRetention,
}
impl RegisterBlock {
    #[doc = "0x00 - chip_id register"]
    #[inline(always)]
    pub const fn chip_id(&self) -> &ChipId {
        &self.chip_id
    }
    #[doc = "0x0c - clk_gating register"]
    #[inline(always)]
    pub const fn clk_gating(&self) -> &ClkGating {
        &self.clk_gating
    }
    #[doc = "0x10 - reset register"]
    #[inline(always)]
    pub const fn reset(&self) -> &Reset {
        &self.reset
    }
    #[doc = "0x1c - flash_delay register"]
    #[inline(always)]
    pub const fn flash_delay(&self) -> &FlashDelay {
        &self.flash_delay
    }
    #[doc = "0x20 - modem_subchip_reset_req register"]
    #[inline(always)]
    pub const fn modem_subchip_reset_req(&self) -> &ModemSubchipResetReq {
        &self.modem_subchip_reset_req
    }
    #[doc = "0x24 - mac_subsys_reset_req register"]
    #[inline(always)]
    pub const fn mac_subsys_reset_req(&self) -> &MacSubsysResetReq {
        &self.mac_subsys_reset_req
    }
    #[doc = "0x28 - usb_subsys_reset_req register"]
    #[inline(always)]
    pub const fn usb_subsys_reset_req(&self) -> &UsbSubsysResetReq {
        &self.usb_subsys_reset_req
    }
    #[doc = "0x2c - dsp_subsys_reset_req register"]
    #[inline(always)]
    pub const fn dsp_subsys_reset_req(&self) -> &DspSubsysResetReq {
        &self.dsp_subsys_reset_req
    }
    #[doc = "0x30 - modem_core_reset_phy_hclk register"]
    #[inline(always)]
    pub const fn modem_core_reset_phy_hclk(&self) -> &ModemCoreResetPhyHclk {
        &self.modem_core_reset_phy_hclk
    }
    #[doc = "0x34 - debug13 register"]
    #[inline(always)]
    pub const fn debug13(&self) -> &Debug13 {
        &self.debug13
    }
    #[doc = "0x38 - debug14_modem_bank register"]
    #[inline(always)]
    pub const fn debug14_modem_bank(&self) -> &Debug14ModemBank {
        &self.debug14_modem_bank
    }
    #[doc = "0x3c - debug15_mac_bank register"]
    #[inline(always)]
    pub const fn debug15_mac_bank(&self) -> &Debug15MacBank {
        &self.debug15_mac_bank
    }
    #[doc = "0x40 - analog_spi register"]
    #[inline(always)]
    pub const fn analog_spi(&self) -> &AnalogSpi {
        &self.analog_spi
    }
    #[doc = "0x58 - analog_ctrl0 register"]
    #[inline(always)]
    pub const fn analog_ctrl0(&self) -> &AnalogCtrl0 {
        &self.analog_ctrl0
    }
    #[doc = "0x5c - analog_ctrl1 register"]
    #[inline(always)]
    pub const fn analog_ctrl1(&self) -> &AnalogCtrl1 {
        &self.analog_ctrl1
    }
    #[doc = "0x60 - analog_ctrl2 register"]
    #[inline(always)]
    pub const fn analog_ctrl2(&self) -> &AnalogCtrl2 {
        &self.analog_ctrl2
    }
    #[doc = "0x64 - analog_ctrl3 register"]
    #[inline(always)]
    pub const fn analog_ctrl3(&self) -> &AnalogCtrl3 {
        &self.analog_ctrl3
    }
    #[doc = "0x68 - analog_ctrl4 register"]
    #[inline(always)]
    pub const fn analog_ctrl4(&self) -> &AnalogCtrl4 {
        &self.analog_ctrl4
    }
    #[doc = "0x6c - analog_ctrl5 register"]
    #[inline(always)]
    pub const fn analog_ctrl5(&self) -> &AnalogCtrl5 {
        &self.analog_ctrl5
    }
    #[doc = "0x70 - analog_ctrl6 register"]
    #[inline(always)]
    pub const fn analog_ctrl6(&self) -> &AnalogCtrl6 {
        &self.analog_ctrl6
    }
    #[doc = "0x74 - efuse_ctrl register"]
    #[inline(always)]
    pub const fn efuse_ctrl(&self) -> &EfuseCtrl {
        &self.efuse_ctrl
    }
    #[doc = "0x78 - efuse_optr register"]
    #[inline(always)]
    pub const fn efuse_optr(&self) -> &EfuseOptr {
        &self.efuse_optr
    }
    #[doc = "0x7c - dma_prio_val register"]
    #[inline(always)]
    pub const fn dma_prio_val(&self) -> &DmaPrioVal {
        &self.dma_prio_val
    }
    #[doc = "0x80 - ble_subsys_reset_req register"]
    #[inline(always)]
    pub const fn ble_subsys_reset_req(&self) -> &BleSubsysResetReq {
        &self.ble_subsys_reset_req
    }
    #[doc = "0x84 - analog_state register"]
    #[inline(always)]
    pub const fn analog_state(&self) -> &AnalogState {
        &self.analog_state
    }
    #[doc = "0x100 - low_pwr_clk register"]
    #[inline(always)]
    pub const fn low_pwr_clk(&self) -> &LowPwrClk {
        &self.low_pwr_clk
    }
    #[doc = "0x104 - sleep register"]
    #[inline(always)]
    pub const fn sleep(&self) -> &Sleep {
        &self.sleep
    }
    #[doc = "0x108 - digtal_vdd register"]
    #[inline(always)]
    pub const fn digtal_vdd(&self) -> &DigtalVdd {
        &self.digtal_vdd
    }
    #[doc = "0x10c - pwr_mac_modem register"]
    #[inline(always)]
    pub const fn pwr_mac_modem(&self) -> &PwrMacModem {
        &self.pwr_mac_modem
    }
    #[doc = "0x110 - dsp_pwr register"]
    #[inline(always)]
    pub const fn dsp_pwr(&self) -> &DspPwr {
        &self.dsp_pwr
    }
    #[doc = "0x114 - usb_pwr register"]
    #[inline(always)]
    pub const fn usb_pwr(&self) -> &UsbPwr {
        &self.usb_pwr
    }
    #[doc = "0x118 - pmu_status register"]
    #[inline(always)]
    pub const fn pmu_status(&self) -> &PmuStatus {
        &self.pmu_status
    }
    #[doc = "0x11c - rosc_timer register"]
    #[inline(always)]
    pub const fn rosc_timer(&self) -> &RoscTimer {
        &self.rosc_timer
    }
    #[doc = "0x120 - gpio_wakeup_en register"]
    #[inline(always)]
    pub const fn gpio_wakeup_en(&self) -> &GpioWakeupEn {
        &self.gpio_wakeup_en
    }
    #[doc = "0x124 - gpio_wakeup_type register"]
    #[inline(always)]
    pub const fn gpio_wakeup_type(&self) -> &GpioWakeupType {
        &self.gpio_wakeup_type
    }
    #[doc = "0x128 - gpio_wakeup_int_status register"]
    #[inline(always)]
    pub const fn gpio_wakeup_int_status(&self) -> &GpioWakeupIntStatus {
        &self.gpio_wakeup_int_status
    }
    #[doc = "0x12c - block_en_cfg register"]
    #[inline(always)]
    pub const fn block_en_cfg(&self) -> &BlockEnCfg {
        &self.block_en_cfg
    }
    #[doc = "0x130 - bias register"]
    #[inline(always)]
    pub const fn bias(&self) -> &Bias {
        &self.bias
    }
    #[doc = "0x134 - rosc_cal register"]
    #[inline(always)]
    pub const fn rosc_cal(&self) -> &RoscCal {
        &self.rosc_cal
    }
    #[doc = "0x138 - gpio_wakeup_type_select register"]
    #[inline(always)]
    pub const fn gpio_wakeup_type_select(&self) -> &GpioWakeupTypeSelect {
        &self.gpio_wakeup_type_select
    }
    #[doc = "0x13c - block_en_mux register"]
    #[inline(always)]
    pub const fn block_en_mux(&self) -> &BlockEnMux {
        &self.block_en_mux
    }
    #[doc = "0x140 - rosc_timer_h register"]
    #[inline(always)]
    pub const fn rosc_timer_h(&self) -> &RoscTimerH {
        &self.rosc_timer_h
    }
    #[doc = "0x150 - sw_retention register"]
    #[inline(always)]
    pub const fn sw_retention(&self) -> &SwRetention {
        &self.sw_retention
    }
}
#[doc = "chip_id (rw) register accessor: chip_id register\n\nYou can [`read`](crate::Reg::read) this register and get [`chip_id::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`chip_id::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@chip_id`] module"]
#[doc(alias = "chip_id")]
pub type ChipId = crate::Reg<chip_id::ChipIdSpec>;
#[doc = "chip_id register"]
pub mod chip_id;
#[doc = "clk_gating (rw) register accessor: clk_gating register\n\nYou can [`read`](crate::Reg::read) this register and get [`clk_gating::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`clk_gating::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@clk_gating`] module"]
#[doc(alias = "clk_gating")]
pub type ClkGating = crate::Reg<clk_gating::ClkGatingSpec>;
#[doc = "clk_gating register"]
pub mod clk_gating;
#[doc = "reset (rw) register accessor: reset register\n\nYou can [`read`](crate::Reg::read) this register and get [`reset::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`reset::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@reset`] module"]
#[doc(alias = "reset")]
pub type Reset = crate::Reg<reset::ResetSpec>;
#[doc = "reset register"]
pub mod reset;
#[doc = "flash_delay (rw) register accessor: flash_delay register\n\nYou can [`read`](crate::Reg::read) this register and get [`flash_delay::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`flash_delay::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@flash_delay`] module"]
#[doc(alias = "flash_delay")]
pub type FlashDelay = crate::Reg<flash_delay::FlashDelaySpec>;
#[doc = "flash_delay register"]
pub mod flash_delay;
#[doc = "modem_subchip_reset_req (rw) register accessor: modem_subchip_reset_req register\n\nYou can [`read`](crate::Reg::read) this register and get [`modem_subchip_reset_req::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`modem_subchip_reset_req::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@modem_subchip_reset_req`] module"]
#[doc(alias = "modem_subchip_reset_req")]
pub type ModemSubchipResetReq = crate::Reg<modem_subchip_reset_req::ModemSubchipResetReqSpec>;
#[doc = "modem_subchip_reset_req register"]
pub mod modem_subchip_reset_req;
#[doc = "mac_subsys_reset_req (rw) register accessor: mac_subsys_reset_req register\n\nYou can [`read`](crate::Reg::read) this register and get [`mac_subsys_reset_req::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mac_subsys_reset_req::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mac_subsys_reset_req`] module"]
#[doc(alias = "mac_subsys_reset_req")]
pub type MacSubsysResetReq = crate::Reg<mac_subsys_reset_req::MacSubsysResetReqSpec>;
#[doc = "mac_subsys_reset_req register"]
pub mod mac_subsys_reset_req;
#[doc = "usb_subsys_reset_req (rw) register accessor: usb_subsys_reset_req register\n\nYou can [`read`](crate::Reg::read) this register and get [`usb_subsys_reset_req::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`usb_subsys_reset_req::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@usb_subsys_reset_req`] module"]
#[doc(alias = "usb_subsys_reset_req")]
pub type UsbSubsysResetReq = crate::Reg<usb_subsys_reset_req::UsbSubsysResetReqSpec>;
#[doc = "usb_subsys_reset_req register"]
pub mod usb_subsys_reset_req;
#[doc = "dsp_subsys_reset_req (rw) register accessor: dsp_subsys_reset_req register\n\nYou can [`read`](crate::Reg::read) this register and get [`dsp_subsys_reset_req::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dsp_subsys_reset_req::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dsp_subsys_reset_req`] module"]
#[doc(alias = "dsp_subsys_reset_req")]
pub type DspSubsysResetReq = crate::Reg<dsp_subsys_reset_req::DspSubsysResetReqSpec>;
#[doc = "dsp_subsys_reset_req register"]
pub mod dsp_subsys_reset_req;
#[doc = "modem_core_reset_phy_hclk (rw) register accessor: modem_core_reset_phy_hclk register\n\nYou can [`read`](crate::Reg::read) this register and get [`modem_core_reset_phy_hclk::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`modem_core_reset_phy_hclk::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@modem_core_reset_phy_hclk`] module"]
#[doc(alias = "modem_core_reset_phy_hclk")]
pub type ModemCoreResetPhyHclk = crate::Reg<modem_core_reset_phy_hclk::ModemCoreResetPhyHclkSpec>;
#[doc = "modem_core_reset_phy_hclk register"]
pub mod modem_core_reset_phy_hclk;
#[doc = "debug13 (rw) register accessor: debug13 register\n\nYou can [`read`](crate::Reg::read) this register and get [`debug13::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`debug13::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@debug13`] module"]
#[doc(alias = "debug13")]
pub type Debug13 = crate::Reg<debug13::Debug13Spec>;
#[doc = "debug13 register"]
pub mod debug13;
#[doc = "debug14_modem_bank (rw) register accessor: debug14_modem_bank register\n\nYou can [`read`](crate::Reg::read) this register and get [`debug14_modem_bank::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`debug14_modem_bank::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@debug14_modem_bank`] module"]
#[doc(alias = "debug14_modem_bank")]
pub type Debug14ModemBank = crate::Reg<debug14_modem_bank::Debug14ModemBankSpec>;
#[doc = "debug14_modem_bank register"]
pub mod debug14_modem_bank;
#[doc = "debug15_mac_bank (rw) register accessor: debug15_mac_bank register\n\nYou can [`read`](crate::Reg::read) this register and get [`debug15_mac_bank::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`debug15_mac_bank::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@debug15_mac_bank`] module"]
#[doc(alias = "debug15_mac_bank")]
pub type Debug15MacBank = crate::Reg<debug15_mac_bank::Debug15MacBankSpec>;
#[doc = "debug15_mac_bank register"]
pub mod debug15_mac_bank;
#[doc = "analog_spi (rw) register accessor: analog_spi register\n\nYou can [`read`](crate::Reg::read) this register and get [`analog_spi::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`analog_spi::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@analog_spi`] module"]
#[doc(alias = "analog_spi")]
pub type AnalogSpi = crate::Reg<analog_spi::AnalogSpiSpec>;
#[doc = "analog_spi register"]
pub mod analog_spi;
#[doc = "analog_ctrl0 (rw) register accessor: analog_ctrl0 register\n\nYou can [`read`](crate::Reg::read) this register and get [`analog_ctrl0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`analog_ctrl0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@analog_ctrl0`] module"]
#[doc(alias = "analog_ctrl0")]
pub type AnalogCtrl0 = crate::Reg<analog_ctrl0::AnalogCtrl0Spec>;
#[doc = "analog_ctrl0 register"]
pub mod analog_ctrl0;
#[doc = "analog_ctrl1 (rw) register accessor: analog_ctrl1 register\n\nYou can [`read`](crate::Reg::read) this register and get [`analog_ctrl1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`analog_ctrl1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@analog_ctrl1`] module"]
#[doc(alias = "analog_ctrl1")]
pub type AnalogCtrl1 = crate::Reg<analog_ctrl1::AnalogCtrl1Spec>;
#[doc = "analog_ctrl1 register"]
pub mod analog_ctrl1;
#[doc = "analog_ctrl2 (rw) register accessor: analog_ctrl2 register\n\nYou can [`read`](crate::Reg::read) this register and get [`analog_ctrl2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`analog_ctrl2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@analog_ctrl2`] module"]
#[doc(alias = "analog_ctrl2")]
pub type AnalogCtrl2 = crate::Reg<analog_ctrl2::AnalogCtrl2Spec>;
#[doc = "analog_ctrl2 register"]
pub mod analog_ctrl2;
#[doc = "analog_ctrl3 (rw) register accessor: analog_ctrl3 register\n\nYou can [`read`](crate::Reg::read) this register and get [`analog_ctrl3::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`analog_ctrl3::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@analog_ctrl3`] module"]
#[doc(alias = "analog_ctrl3")]
pub type AnalogCtrl3 = crate::Reg<analog_ctrl3::AnalogCtrl3Spec>;
#[doc = "analog_ctrl3 register"]
pub mod analog_ctrl3;
#[doc = "analog_ctrl4 (rw) register accessor: analog_ctrl4 register\n\nYou can [`read`](crate::Reg::read) this register and get [`analog_ctrl4::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`analog_ctrl4::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@analog_ctrl4`] module"]
#[doc(alias = "analog_ctrl4")]
pub type AnalogCtrl4 = crate::Reg<analog_ctrl4::AnalogCtrl4Spec>;
#[doc = "analog_ctrl4 register"]
pub mod analog_ctrl4;
#[doc = "analog_ctrl5 (rw) register accessor: analog_ctrl5 register\n\nYou can [`read`](crate::Reg::read) this register and get [`analog_ctrl5::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`analog_ctrl5::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@analog_ctrl5`] module"]
#[doc(alias = "analog_ctrl5")]
pub type AnalogCtrl5 = crate::Reg<analog_ctrl5::AnalogCtrl5Spec>;
#[doc = "analog_ctrl5 register"]
pub mod analog_ctrl5;
#[doc = "analog_ctrl6 (rw) register accessor: analog_ctrl6 register\n\nYou can [`read`](crate::Reg::read) this register and get [`analog_ctrl6::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`analog_ctrl6::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@analog_ctrl6`] module"]
#[doc(alias = "analog_ctrl6")]
pub type AnalogCtrl6 = crate::Reg<analog_ctrl6::AnalogCtrl6Spec>;
#[doc = "analog_ctrl6 register"]
pub mod analog_ctrl6;
#[doc = "efuse_ctrl (rw) register accessor: efuse_ctrl register\n\nYou can [`read`](crate::Reg::read) this register and get [`efuse_ctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`efuse_ctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@efuse_ctrl`] module"]
#[doc(alias = "efuse_ctrl")]
pub type EfuseCtrl = crate::Reg<efuse_ctrl::EfuseCtrlSpec>;
#[doc = "efuse_ctrl register"]
pub mod efuse_ctrl;
#[doc = "efuse_optr (rw) register accessor: efuse_optr register\n\nYou can [`read`](crate::Reg::read) this register and get [`efuse_optr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`efuse_optr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@efuse_optr`] module"]
#[doc(alias = "efuse_optr")]
pub type EfuseOptr = crate::Reg<efuse_optr::EfuseOptrSpec>;
#[doc = "efuse_optr register"]
pub mod efuse_optr;
#[doc = "dma_prio_val (rw) register accessor: dma_prio_val register\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_prio_val::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_prio_val::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma_prio_val`] module"]
#[doc(alias = "dma_prio_val")]
pub type DmaPrioVal = crate::Reg<dma_prio_val::DmaPrioValSpec>;
#[doc = "dma_prio_val register"]
pub mod dma_prio_val;
#[doc = "ble_subsys_reset_req (rw) register accessor: ble_subsys_reset_req register\n\nYou can [`read`](crate::Reg::read) this register and get [`ble_subsys_reset_req::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ble_subsys_reset_req::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ble_subsys_reset_req`] module"]
#[doc(alias = "ble_subsys_reset_req")]
pub type BleSubsysResetReq = crate::Reg<ble_subsys_reset_req::BleSubsysResetReqSpec>;
#[doc = "ble_subsys_reset_req register"]
pub mod ble_subsys_reset_req;
#[doc = "analog_state (rw) register accessor: analog_state register\n\nYou can [`read`](crate::Reg::read) this register and get [`analog_state::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`analog_state::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@analog_state`] module"]
#[doc(alias = "analog_state")]
pub type AnalogState = crate::Reg<analog_state::AnalogStateSpec>;
#[doc = "analog_state register"]
pub mod analog_state;
#[doc = "low_pwr_clk (rw) register accessor: low_pwr_clk register\n\nYou can [`read`](crate::Reg::read) this register and get [`low_pwr_clk::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`low_pwr_clk::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@low_pwr_clk`] module"]
#[doc(alias = "low_pwr_clk")]
pub type LowPwrClk = crate::Reg<low_pwr_clk::LowPwrClkSpec>;
#[doc = "low_pwr_clk register"]
pub mod low_pwr_clk;
#[doc = "sleep (rw) register accessor: sleep register\n\nYou can [`read`](crate::Reg::read) this register and get [`sleep::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`sleep::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@sleep`] module"]
#[doc(alias = "sleep")]
pub type Sleep = crate::Reg<sleep::SleepSpec>;
#[doc = "sleep register"]
pub mod sleep;
#[doc = "digtal_vdd (rw) register accessor: digtal_vdd register\n\nYou can [`read`](crate::Reg::read) this register and get [`digtal_vdd::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`digtal_vdd::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@digtal_vdd`] module"]
#[doc(alias = "digtal_vdd")]
pub type DigtalVdd = crate::Reg<digtal_vdd::DigtalVddSpec>;
#[doc = "digtal_vdd register"]
pub mod digtal_vdd;
#[doc = "pwr_mac_modem (rw) register accessor: pwr_mac_modem register\n\nYou can [`read`](crate::Reg::read) this register and get [`pwr_mac_modem::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwr_mac_modem::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pwr_mac_modem`] module"]
#[doc(alias = "pwr_mac_modem")]
pub type PwrMacModem = crate::Reg<pwr_mac_modem::PwrMacModemSpec>;
#[doc = "pwr_mac_modem register"]
pub mod pwr_mac_modem;
#[doc = "dsp_pwr (rw) register accessor: dsp_pwr register\n\nYou can [`read`](crate::Reg::read) this register and get [`dsp_pwr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dsp_pwr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dsp_pwr`] module"]
#[doc(alias = "dsp_pwr")]
pub type DspPwr = crate::Reg<dsp_pwr::DspPwrSpec>;
#[doc = "dsp_pwr register"]
pub mod dsp_pwr;
#[doc = "usb_pwr (rw) register accessor: usb_pwr register\n\nYou can [`read`](crate::Reg::read) this register and get [`usb_pwr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`usb_pwr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@usb_pwr`] module"]
#[doc(alias = "usb_pwr")]
pub type UsbPwr = crate::Reg<usb_pwr::UsbPwrSpec>;
#[doc = "usb_pwr register"]
pub mod usb_pwr;
#[doc = "pmu_status (rw) register accessor: pmu_status register\n\nYou can [`read`](crate::Reg::read) this register and get [`pmu_status::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pmu_status::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pmu_status`] module"]
#[doc(alias = "pmu_status")]
pub type PmuStatus = crate::Reg<pmu_status::PmuStatusSpec>;
#[doc = "pmu_status register"]
pub mod pmu_status;
#[doc = "rosc_timer (rw) register accessor: rosc_timer register\n\nYou can [`read`](crate::Reg::read) this register and get [`rosc_timer::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rosc_timer::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rosc_timer`] module"]
#[doc(alias = "rosc_timer")]
pub type RoscTimer = crate::Reg<rosc_timer::RoscTimerSpec>;
#[doc = "rosc_timer register"]
pub mod rosc_timer;
#[doc = "gpio_wakeup_en (rw) register accessor: gpio_wakeup_en register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_wakeup_en::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_wakeup_en::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_wakeup_en`] module"]
#[doc(alias = "gpio_wakeup_en")]
pub type GpioWakeupEn = crate::Reg<gpio_wakeup_en::GpioWakeupEnSpec>;
#[doc = "gpio_wakeup_en register"]
pub mod gpio_wakeup_en;
#[doc = "gpio_wakeup_type (rw) register accessor: gpio_wakeup_type register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_wakeup_type::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_wakeup_type::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_wakeup_type`] module"]
#[doc(alias = "gpio_wakeup_type")]
pub type GpioWakeupType = crate::Reg<gpio_wakeup_type::GpioWakeupTypeSpec>;
#[doc = "gpio_wakeup_type register"]
pub mod gpio_wakeup_type;
#[doc = "gpio_wakeup_int_status (rw) register accessor: gpio_wakeup_int_status register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_wakeup_int_status::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_wakeup_int_status::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_wakeup_int_status`] module"]
#[doc(alias = "gpio_wakeup_int_status")]
pub type GpioWakeupIntStatus = crate::Reg<gpio_wakeup_int_status::GpioWakeupIntStatusSpec>;
#[doc = "gpio_wakeup_int_status register"]
pub mod gpio_wakeup_int_status;
#[doc = "block_en_cfg (rw) register accessor: block_en_cfg register\n\nYou can [`read`](crate::Reg::read) this register and get [`block_en_cfg::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`block_en_cfg::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@block_en_cfg`] module"]
#[doc(alias = "block_en_cfg")]
pub type BlockEnCfg = crate::Reg<block_en_cfg::BlockEnCfgSpec>;
#[doc = "block_en_cfg register"]
pub mod block_en_cfg;
#[doc = "bias (rw) register accessor: bias register\n\nYou can [`read`](crate::Reg::read) this register and get [`bias::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bias::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@bias`] module"]
#[doc(alias = "bias")]
pub type Bias = crate::Reg<bias::BiasSpec>;
#[doc = "bias register"]
pub mod bias;
#[doc = "rosc_cal (rw) register accessor: rosc_cal register\n\nYou can [`read`](crate::Reg::read) this register and get [`rosc_cal::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rosc_cal::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rosc_cal`] module"]
#[doc(alias = "rosc_cal")]
pub type RoscCal = crate::Reg<rosc_cal::RoscCalSpec>;
#[doc = "rosc_cal register"]
pub mod rosc_cal;
#[doc = "gpio_wakeup_type_select (rw) register accessor: gpio_wakeup_type_select register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_wakeup_type_select::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_wakeup_type_select::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_wakeup_type_select`] module"]
#[doc(alias = "gpio_wakeup_type_select")]
pub type GpioWakeupTypeSelect = crate::Reg<gpio_wakeup_type_select::GpioWakeupTypeSelectSpec>;
#[doc = "gpio_wakeup_type_select register"]
pub mod gpio_wakeup_type_select;
#[doc = "block_en_mux (rw) register accessor: block_en_mux register\n\nYou can [`read`](crate::Reg::read) this register and get [`block_en_mux::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`block_en_mux::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@block_en_mux`] module"]
#[doc(alias = "block_en_mux")]
pub type BlockEnMux = crate::Reg<block_en_mux::BlockEnMuxSpec>;
#[doc = "block_en_mux register"]
pub mod block_en_mux;
#[doc = "rosc_timer_h (rw) register accessor: rosc_timer_h register\n\nYou can [`read`](crate::Reg::read) this register and get [`rosc_timer_h::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rosc_timer_h::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rosc_timer_h`] module"]
#[doc(alias = "rosc_timer_h")]
pub type RoscTimerH = crate::Reg<rosc_timer_h::RoscTimerHSpec>;
#[doc = "rosc_timer_h register"]
pub mod rosc_timer_h;
#[doc = "sw_retention (rw) register accessor: sw_retention register\n\nYou can [`read`](crate::Reg::read) this register and get [`sw_retention::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`sw_retention::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@sw_retention`] module"]
#[doc(alias = "sw_retention")]
pub type SwRetention = crate::Reg<sw_retention::SwRetentionSpec>;
#[doc = "sw_retention register"]
pub mod sw_retention;
