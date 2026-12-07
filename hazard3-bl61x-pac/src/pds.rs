#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    pds_ctl: PdsCtl,
    pds_time1: PdsTime1,
    _reserved2: [u8; 0x04],
    pds_int: PdsInt,
    pds_ctl2: PdsCtl2,
    pds_ctl3: PdsCtl3,
    pds_ctl4: PdsCtl4,
    pds_stat: PdsStat,
    pds_ram1: PdsRam1,
    pds_ctl5: PdsCtl5,
    pds_ram2: PdsRam2,
    _reserved10: [u8; 0x04],
    pds_gpio_i_set: PdsGpioISet,
    pds_gpio_pd_set: PdsGpioPdSet,
    _reserved12: [u8; 0x08],
    pds_gpio_int: PdsGpioInt,
    pds_gpio_stat: PdsGpioStat,
    pds_ram3: PdsRam3,
    pds_ram4: PdsRam4,
    _reserved16: [u8; 0xc4],
    cpu_core_cfg1: CpuCoreCfg1,
    _reserved17: [u8; 0x30],
    cpu_core_cfg14: CpuCoreCfg14,
    _reserved18: [u8; 0x01b4],
    rc32m_ctrl0: Rc32mCtrl0,
    rc32m_ctrl1: Rc32mCtrl1,
    rc32m_ctrl2: Rc32mCtrl2,
    _reserved21: [u8; 0xf4],
    pu_rst_clkpll: PuRstClkpll,
    _reserved22: [u8; 0xfc],
    usb_ctl: UsbCtl,
    usb_phy_ctrl: UsbPhyCtrl,
    _reserved24: [u8; 0x04f8],
    touch_config: TouchConfig,
    touch_channel: TouchChannel,
    touch_process: TouchProcess,
    touch_sleep: TouchSleep,
    touch_delay: TouchDelay,
    touch_force: [TouchForce; 6],
    touch_voltage: [TouchVoltage; 3],
    touch_raw: [TouchRaw; 12],
    _reserved32: [u8; 0x64],
    touch_interrupt_0: TouchInterrupt0,
    touch_interrupt_1: TouchInterrupt1,
}
impl RegisterBlock {
    #[doc = "0x00 - PDS_CTL register"]
    #[inline(always)]
    pub const fn pds_ctl(&self) -> &PdsCtl {
        &self.pds_ctl
    }
    #[doc = "0x04 - PDS_TIME1 register"]
    #[inline(always)]
    pub const fn pds_time1(&self) -> &PdsTime1 {
        &self.pds_time1
    }
    #[doc = "0x0c - PDS_INT register"]
    #[inline(always)]
    pub const fn pds_int(&self) -> &PdsInt {
        &self.pds_int
    }
    #[doc = "0x10 - PDS_CTL2 register"]
    #[inline(always)]
    pub const fn pds_ctl2(&self) -> &PdsCtl2 {
        &self.pds_ctl2
    }
    #[doc = "0x14 - PDS_CTL3 register"]
    #[inline(always)]
    pub const fn pds_ctl3(&self) -> &PdsCtl3 {
        &self.pds_ctl3
    }
    #[doc = "0x18 - PDS_CTL4 register"]
    #[inline(always)]
    pub const fn pds_ctl4(&self) -> &PdsCtl4 {
        &self.pds_ctl4
    }
    #[doc = "0x1c - pds_stat register"]
    #[inline(always)]
    pub const fn pds_stat(&self) -> &PdsStat {
        &self.pds_stat
    }
    #[doc = "0x20 - pds_ram1 register"]
    #[inline(always)]
    pub const fn pds_ram1(&self) -> &PdsRam1 {
        &self.pds_ram1
    }
    #[doc = "0x24 - PDS_CTL5 register"]
    #[inline(always)]
    pub const fn pds_ctl5(&self) -> &PdsCtl5 {
        &self.pds_ctl5
    }
    #[doc = "0x28 - PDS_RAM2 register"]
    #[inline(always)]
    pub const fn pds_ram2(&self) -> &PdsRam2 {
        &self.pds_ram2
    }
    #[doc = "0x30 - pds_gpio_i_set register"]
    #[inline(always)]
    pub const fn pds_gpio_i_set(&self) -> &PdsGpioISet {
        &self.pds_gpio_i_set
    }
    #[doc = "0x34 - pds_gpio_pd_set register"]
    #[inline(always)]
    pub const fn pds_gpio_pd_set(&self) -> &PdsGpioPdSet {
        &self.pds_gpio_pd_set
    }
    #[doc = "0x40 - pds_gpio_int register"]
    #[inline(always)]
    pub const fn pds_gpio_int(&self) -> &PdsGpioInt {
        &self.pds_gpio_int
    }
    #[doc = "0x44 - pds_gpio_stat register"]
    #[inline(always)]
    pub const fn pds_gpio_stat(&self) -> &PdsGpioStat {
        &self.pds_gpio_stat
    }
    #[doc = "0x48 - PDS_RAM3 register"]
    #[inline(always)]
    pub const fn pds_ram3(&self) -> &PdsRam3 {
        &self.pds_ram3
    }
    #[doc = "0x4c - PDS_RAM4 register"]
    #[inline(always)]
    pub const fn pds_ram4(&self) -> &PdsRam4 {
        &self.pds_ram4
    }
    #[doc = "0x114 - cpu_core_cfg1 register"]
    #[inline(always)]
    pub const fn cpu_core_cfg1(&self) -> &CpuCoreCfg1 {
        &self.cpu_core_cfg1
    }
    #[doc = "0x148 - cpu_core_cfg14 register"]
    #[inline(always)]
    pub const fn cpu_core_cfg14(&self) -> &CpuCoreCfg14 {
        &self.cpu_core_cfg14
    }
    #[doc = "0x300 - rc32m_ctrl0 register"]
    #[inline(always)]
    pub const fn rc32m_ctrl0(&self) -> &Rc32mCtrl0 {
        &self.rc32m_ctrl0
    }
    #[doc = "0x304 - rc32m_ctrl1 register"]
    #[inline(always)]
    pub const fn rc32m_ctrl1(&self) -> &Rc32mCtrl1 {
        &self.rc32m_ctrl1
    }
    #[doc = "0x308 - rc32m_ctrl2 register"]
    #[inline(always)]
    pub const fn rc32m_ctrl2(&self) -> &Rc32mCtrl2 {
        &self.rc32m_ctrl2
    }
    #[doc = "0x400 - pu_rst_clkpll register"]
    #[inline(always)]
    pub const fn pu_rst_clkpll(&self) -> &PuRstClkpll {
        &self.pu_rst_clkpll
    }
    #[doc = "0x500 - usb_ctl register"]
    #[inline(always)]
    pub const fn usb_ctl(&self) -> &UsbCtl {
        &self.usb_ctl
    }
    #[doc = "0x504 - usb_phy_ctrl register"]
    #[inline(always)]
    pub const fn usb_phy_ctrl(&self) -> &UsbPhyCtrl {
        &self.usb_phy_ctrl
    }
    #[doc = "0xa00 - ??"]
    #[inline(always)]
    pub const fn touch_config(&self) -> &TouchConfig {
        &self.touch_config
    }
    #[doc = "0xa04 - ??"]
    #[inline(always)]
    pub const fn touch_channel(&self) -> &TouchChannel {
        &self.touch_channel
    }
    #[doc = "0xa08 - ??"]
    #[inline(always)]
    pub const fn touch_process(&self) -> &TouchProcess {
        &self.touch_process
    }
    #[doc = "0xa0c - ??"]
    #[inline(always)]
    pub const fn touch_sleep(&self) -> &TouchSleep {
        &self.touch_sleep
    }
    #[doc = "0xa10 - ??"]
    #[inline(always)]
    pub const fn touch_delay(&self) -> &TouchDelay {
        &self.touch_delay
    }
    #[doc = "0xa14..0xa2c - ??"]
    #[inline(always)]
    pub const fn touch_force(&self, n: usize) -> &TouchForce {
        &self.touch_force[n]
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0xa14..0xa2c - ??"]
    #[inline(always)]
    pub fn touch_force_iter(&self) -> impl Iterator<Item = &TouchForce> {
        self.touch_force.iter()
    }
    #[doc = "0xa2c..0xa38 - ??"]
    #[inline(always)]
    pub const fn touch_voltage(&self, n: usize) -> &TouchVoltage {
        &self.touch_voltage[n]
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0xa2c..0xa38 - ??"]
    #[inline(always)]
    pub fn touch_voltage_iter(&self) -> impl Iterator<Item = &TouchVoltage> {
        self.touch_voltage.iter()
    }
    #[doc = "0xa38..0xa68 - ??"]
    #[inline(always)]
    pub const fn touch_raw(&self, n: usize) -> &TouchRaw {
        &self.touch_raw[n]
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0xa38..0xa68 - ??"]
    #[inline(always)]
    pub fn touch_raw_iter(&self) -> impl Iterator<Item = &TouchRaw> {
        self.touch_raw.iter()
    }
    #[doc = "0xacc - ??"]
    #[inline(always)]
    pub const fn touch_interrupt_0(&self) -> &TouchInterrupt0 {
        &self.touch_interrupt_0
    }
    #[doc = "0xad0 - ??"]
    #[inline(always)]
    pub const fn touch_interrupt_1(&self) -> &TouchInterrupt1 {
        &self.touch_interrupt_1
    }
}
#[doc = "pds_ctl (rw) register accessor: PDS_CTL register\n\nYou can [`read`](crate::Reg::read) this register and get [`pds_ctl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pds_ctl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pds_ctl`] module"]
#[doc(alias = "pds_ctl")]
pub type PdsCtl = crate::Reg<pds_ctl::PdsCtlSpec>;
#[doc = "PDS_CTL register"]
pub mod pds_ctl;
#[doc = "pds_time1 (rw) register accessor: PDS_TIME1 register\n\nYou can [`read`](crate::Reg::read) this register and get [`pds_time1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pds_time1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pds_time1`] module"]
#[doc(alias = "pds_time1")]
pub type PdsTime1 = crate::Reg<pds_time1::PdsTime1Spec>;
#[doc = "PDS_TIME1 register"]
pub mod pds_time1;
#[doc = "pds_int (rw) register accessor: PDS_INT register\n\nYou can [`read`](crate::Reg::read) this register and get [`pds_int::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pds_int::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pds_int`] module"]
#[doc(alias = "pds_int")]
pub type PdsInt = crate::Reg<pds_int::PdsIntSpec>;
#[doc = "PDS_INT register"]
pub mod pds_int;
#[doc = "pds_ctl2 (rw) register accessor: PDS_CTL2 register\n\nYou can [`read`](crate::Reg::read) this register and get [`pds_ctl2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pds_ctl2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pds_ctl2`] module"]
#[doc(alias = "pds_ctl2")]
pub type PdsCtl2 = crate::Reg<pds_ctl2::PdsCtl2Spec>;
#[doc = "PDS_CTL2 register"]
pub mod pds_ctl2;
#[doc = "pds_ctl3 (rw) register accessor: PDS_CTL3 register\n\nYou can [`read`](crate::Reg::read) this register and get [`pds_ctl3::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pds_ctl3::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pds_ctl3`] module"]
#[doc(alias = "pds_ctl3")]
pub type PdsCtl3 = crate::Reg<pds_ctl3::PdsCtl3Spec>;
#[doc = "PDS_CTL3 register"]
pub mod pds_ctl3;
#[doc = "pds_ctl4 (rw) register accessor: PDS_CTL4 register\n\nYou can [`read`](crate::Reg::read) this register and get [`pds_ctl4::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pds_ctl4::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pds_ctl4`] module"]
#[doc(alias = "pds_ctl4")]
pub type PdsCtl4 = crate::Reg<pds_ctl4::PdsCtl4Spec>;
#[doc = "PDS_CTL4 register"]
pub mod pds_ctl4;
#[doc = "pds_stat (rw) register accessor: pds_stat register\n\nYou can [`read`](crate::Reg::read) this register and get [`pds_stat::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pds_stat::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pds_stat`] module"]
#[doc(alias = "pds_stat")]
pub type PdsStat = crate::Reg<pds_stat::PdsStatSpec>;
#[doc = "pds_stat register"]
pub mod pds_stat;
#[doc = "pds_ram1 (rw) register accessor: pds_ram1 register\n\nYou can [`read`](crate::Reg::read) this register and get [`pds_ram1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pds_ram1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pds_ram1`] module"]
#[doc(alias = "pds_ram1")]
pub type PdsRam1 = crate::Reg<pds_ram1::PdsRam1Spec>;
#[doc = "pds_ram1 register"]
pub mod pds_ram1;
#[doc = "pds_ctl5 (rw) register accessor: PDS_CTL5 register\n\nYou can [`read`](crate::Reg::read) this register and get [`pds_ctl5::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pds_ctl5::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pds_ctl5`] module"]
#[doc(alias = "pds_ctl5")]
pub type PdsCtl5 = crate::Reg<pds_ctl5::PdsCtl5Spec>;
#[doc = "PDS_CTL5 register"]
pub mod pds_ctl5;
#[doc = "pds_ram2 (rw) register accessor: PDS_RAM2 register\n\nYou can [`read`](crate::Reg::read) this register and get [`pds_ram2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pds_ram2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pds_ram2`] module"]
#[doc(alias = "pds_ram2")]
pub type PdsRam2 = crate::Reg<pds_ram2::PdsRam2Spec>;
#[doc = "PDS_RAM2 register"]
pub mod pds_ram2;
#[doc = "pds_gpio_i_set (rw) register accessor: pds_gpio_i_set register\n\nYou can [`read`](crate::Reg::read) this register and get [`pds_gpio_i_set::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pds_gpio_i_set::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pds_gpio_i_set`] module"]
#[doc(alias = "pds_gpio_i_set")]
pub type PdsGpioISet = crate::Reg<pds_gpio_i_set::PdsGpioISetSpec>;
#[doc = "pds_gpio_i_set register"]
pub mod pds_gpio_i_set;
#[doc = "pds_gpio_pd_set (rw) register accessor: pds_gpio_pd_set register\n\nYou can [`read`](crate::Reg::read) this register and get [`pds_gpio_pd_set::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pds_gpio_pd_set::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pds_gpio_pd_set`] module"]
#[doc(alias = "pds_gpio_pd_set")]
pub type PdsGpioPdSet = crate::Reg<pds_gpio_pd_set::PdsGpioPdSetSpec>;
#[doc = "pds_gpio_pd_set register"]
pub mod pds_gpio_pd_set;
#[doc = "pds_gpio_int (rw) register accessor: pds_gpio_int register\n\nYou can [`read`](crate::Reg::read) this register and get [`pds_gpio_int::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pds_gpio_int::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pds_gpio_int`] module"]
#[doc(alias = "pds_gpio_int")]
pub type PdsGpioInt = crate::Reg<pds_gpio_int::PdsGpioIntSpec>;
#[doc = "pds_gpio_int register"]
pub mod pds_gpio_int;
#[doc = "pds_gpio_stat (rw) register accessor: pds_gpio_stat register\n\nYou can [`read`](crate::Reg::read) this register and get [`pds_gpio_stat::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pds_gpio_stat::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pds_gpio_stat`] module"]
#[doc(alias = "pds_gpio_stat")]
pub type PdsGpioStat = crate::Reg<pds_gpio_stat::PdsGpioStatSpec>;
#[doc = "pds_gpio_stat register"]
pub mod pds_gpio_stat;
#[doc = "pds_ram3 (rw) register accessor: PDS_RAM3 register\n\nYou can [`read`](crate::Reg::read) this register and get [`pds_ram3::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pds_ram3::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pds_ram3`] module"]
#[doc(alias = "pds_ram3")]
pub type PdsRam3 = crate::Reg<pds_ram3::PdsRam3Spec>;
#[doc = "PDS_RAM3 register"]
pub mod pds_ram3;
#[doc = "pds_ram4 (rw) register accessor: PDS_RAM4 register\n\nYou can [`read`](crate::Reg::read) this register and get [`pds_ram4::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pds_ram4::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pds_ram4`] module"]
#[doc(alias = "pds_ram4")]
pub type PdsRam4 = crate::Reg<pds_ram4::PdsRam4Spec>;
#[doc = "PDS_RAM4 register"]
pub mod pds_ram4;
#[doc = "cpu_core_cfg1 (rw) register accessor: cpu_core_cfg1 register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_core_cfg1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_core_cfg1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cpu_core_cfg1`] module"]
#[doc(alias = "cpu_core_cfg1")]
pub type CpuCoreCfg1 = crate::Reg<cpu_core_cfg1::CpuCoreCfg1Spec>;
#[doc = "cpu_core_cfg1 register"]
pub mod cpu_core_cfg1;
#[doc = "cpu_core_cfg14 (rw) register accessor: cpu_core_cfg14 register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_core_cfg14::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_core_cfg14::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cpu_core_cfg14`] module"]
#[doc(alias = "cpu_core_cfg14")]
pub type CpuCoreCfg14 = crate::Reg<cpu_core_cfg14::CpuCoreCfg14Spec>;
#[doc = "cpu_core_cfg14 register"]
pub mod cpu_core_cfg14;
#[doc = "rc32m_ctrl0 (rw) register accessor: rc32m_ctrl0 register\n\nYou can [`read`](crate::Reg::read) this register and get [`rc32m_ctrl0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rc32m_ctrl0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rc32m_ctrl0`] module"]
#[doc(alias = "rc32m_ctrl0")]
pub type Rc32mCtrl0 = crate::Reg<rc32m_ctrl0::Rc32mCtrl0Spec>;
#[doc = "rc32m_ctrl0 register"]
pub mod rc32m_ctrl0;
#[doc = "rc32m_ctrl1 (rw) register accessor: rc32m_ctrl1 register\n\nYou can [`read`](crate::Reg::read) this register and get [`rc32m_ctrl1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rc32m_ctrl1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rc32m_ctrl1`] module"]
#[doc(alias = "rc32m_ctrl1")]
pub type Rc32mCtrl1 = crate::Reg<rc32m_ctrl1::Rc32mCtrl1Spec>;
#[doc = "rc32m_ctrl1 register"]
pub mod rc32m_ctrl1;
#[doc = "rc32m_ctrl2 (rw) register accessor: rc32m_ctrl2 register\n\nYou can [`read`](crate::Reg::read) this register and get [`rc32m_ctrl2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rc32m_ctrl2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rc32m_ctrl2`] module"]
#[doc(alias = "rc32m_ctrl2")]
pub type Rc32mCtrl2 = crate::Reg<rc32m_ctrl2::Rc32mCtrl2Spec>;
#[doc = "rc32m_ctrl2 register"]
pub mod rc32m_ctrl2;
#[doc = "pu_rst_clkpll (rw) register accessor: pu_rst_clkpll register\n\nYou can [`read`](crate::Reg::read) this register and get [`pu_rst_clkpll::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pu_rst_clkpll::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pu_rst_clkpll`] module"]
#[doc(alias = "pu_rst_clkpll")]
pub type PuRstClkpll = crate::Reg<pu_rst_clkpll::PuRstClkpllSpec>;
#[doc = "pu_rst_clkpll register"]
pub mod pu_rst_clkpll;
#[doc = "usb_ctl (rw) register accessor: usb_ctl register\n\nYou can [`read`](crate::Reg::read) this register and get [`usb_ctl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`usb_ctl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@usb_ctl`] module"]
#[doc(alias = "usb_ctl")]
pub type UsbCtl = crate::Reg<usb_ctl::UsbCtlSpec>;
#[doc = "usb_ctl register"]
pub mod usb_ctl;
#[doc = "usb_phy_ctrl (rw) register accessor: usb_phy_ctrl register\n\nYou can [`read`](crate::Reg::read) this register and get [`usb_phy_ctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`usb_phy_ctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@usb_phy_ctrl`] module"]
#[doc(alias = "usb_phy_ctrl")]
pub type UsbPhyCtrl = crate::Reg<usb_phy_ctrl::UsbPhyCtrlSpec>;
#[doc = "usb_phy_ctrl register"]
pub mod usb_phy_ctrl;
#[doc = "touch_config (rw) register accessor: ??\n\nYou can [`read`](crate::Reg::read) this register and get [`touch_config::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`touch_config::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@touch_config`] module"]
#[doc(alias = "touch_config")]
pub type TouchConfig = crate::Reg<touch_config::TouchConfigSpec>;
#[doc = "??"]
pub mod touch_config;
#[doc = "touch_channel (rw) register accessor: ??\n\nYou can [`read`](crate::Reg::read) this register and get [`touch_channel::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`touch_channel::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@touch_channel`] module"]
#[doc(alias = "touch_channel")]
pub type TouchChannel = crate::Reg<touch_channel::TouchChannelSpec>;
#[doc = "??"]
pub mod touch_channel;
#[doc = "touch_process (rw) register accessor: ??\n\nYou can [`read`](crate::Reg::read) this register and get [`touch_process::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`touch_process::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@touch_process`] module"]
#[doc(alias = "touch_process")]
pub type TouchProcess = crate::Reg<touch_process::TouchProcessSpec>;
#[doc = "??"]
pub mod touch_process;
#[doc = "touch_sleep (rw) register accessor: ??\n\nYou can [`read`](crate::Reg::read) this register and get [`touch_sleep::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`touch_sleep::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@touch_sleep`] module"]
#[doc(alias = "touch_sleep")]
pub type TouchSleep = crate::Reg<touch_sleep::TouchSleepSpec>;
#[doc = "??"]
pub mod touch_sleep;
#[doc = "touch_delay (rw) register accessor: ??\n\nYou can [`read`](crate::Reg::read) this register and get [`touch_delay::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`touch_delay::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@touch_delay`] module"]
#[doc(alias = "touch_delay")]
pub type TouchDelay = crate::Reg<touch_delay::TouchDelaySpec>;
#[doc = "??"]
pub mod touch_delay;
#[doc = "touch_force (rw) register accessor: ??\n\nYou can [`read`](crate::Reg::read) this register and get [`touch_force::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`touch_force::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@touch_force`] module"]
#[doc(alias = "touch_force")]
pub type TouchForce = crate::Reg<touch_force::TouchForceSpec>;
#[doc = "??"]
pub mod touch_force;
#[doc = "touch_voltage (rw) register accessor: ??\n\nYou can [`read`](crate::Reg::read) this register and get [`touch_voltage::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`touch_voltage::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@touch_voltage`] module"]
#[doc(alias = "touch_voltage")]
pub type TouchVoltage = crate::Reg<touch_voltage::TouchVoltageSpec>;
#[doc = "??"]
pub mod touch_voltage;
#[doc = "touch_raw (rw) register accessor: ??\n\nYou can [`read`](crate::Reg::read) this register and get [`touch_raw::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`touch_raw::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@touch_raw`] module"]
#[doc(alias = "touch_raw")]
pub type TouchRaw = crate::Reg<touch_raw::TouchRawSpec>;
#[doc = "??"]
pub mod touch_raw;
#[doc = "touch_interrupt_0 (rw) register accessor: ??\n\nYou can [`read`](crate::Reg::read) this register and get [`touch_interrupt_0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`touch_interrupt_0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@touch_interrupt_0`] module"]
#[doc(alias = "touch_interrupt_0")]
pub type TouchInterrupt0 = crate::Reg<touch_interrupt_0::TouchInterrupt0Spec>;
#[doc = "??"]
pub mod touch_interrupt_0;
#[doc = "touch_interrupt_1 (rw) register accessor: ??\n\nYou can [`read`](crate::Reg::read) this register and get [`touch_interrupt_1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`touch_interrupt_1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@touch_interrupt_1`] module"]
#[doc(alias = "touch_interrupt_1")]
pub type TouchInterrupt1 = crate::Reg<touch_interrupt_1::TouchInterrupt1Spec>;
#[doc = "??"]
pub mod touch_interrupt_1;
