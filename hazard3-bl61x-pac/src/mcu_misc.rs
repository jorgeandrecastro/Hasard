#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    mcu_bus_cfg0: McuBusCfg0,
    mcu_bus_cfg1: McuBusCfg1,
    _reserved2: [u8; 0x0c],
    mcu_e907_rtc: McuE907Rtc,
    _reserved3: [u8; 0xe8],
    mcu_cfg1: McuCfg1,
    _reserved4: [u8; 0x0c],
    mcu1_log1: Mcu1Log1,
    mcu1_log2: Mcu1Log2,
    mcu1_log3: Mcu1Log3,
    mcu1_log4: Mcu1Log4,
    mcu1_log5: Mcu1Log5,
    _reserved9: [u8; 0xdc],
    cpu_mbist: CpuMbist,
    _reserved10: [u8; 0x04],
    irom1_misr_dataout_0: Irom1MisrDataout0,
    irom1_misr_dataout_1: Irom1MisrDataout1,
}
impl RegisterBlock {
    #[doc = "0x00 - mcu_bus_cfg0 register"]
    #[inline(always)]
    pub const fn mcu_bus_cfg0(&self) -> &McuBusCfg0 {
        &self.mcu_bus_cfg0
    }
    #[doc = "0x04 - mcu_bus_cfg1 register"]
    #[inline(always)]
    pub const fn mcu_bus_cfg1(&self) -> &McuBusCfg1 {
        &self.mcu_bus_cfg1
    }
    #[doc = "0x14 - mcu_e907_rtc register"]
    #[inline(always)]
    pub const fn mcu_e907_rtc(&self) -> &McuE907Rtc {
        &self.mcu_e907_rtc
    }
    #[doc = "0x100 - mcu_cfg1 register"]
    #[inline(always)]
    pub const fn mcu_cfg1(&self) -> &McuCfg1 {
        &self.mcu_cfg1
    }
    #[doc = "0x110 - mcu1_log1 register"]
    #[inline(always)]
    pub const fn mcu1_log1(&self) -> &Mcu1Log1 {
        &self.mcu1_log1
    }
    #[doc = "0x114 - mcu1_log2 register"]
    #[inline(always)]
    pub const fn mcu1_log2(&self) -> &Mcu1Log2 {
        &self.mcu1_log2
    }
    #[doc = "0x118 - mcu1_log3 register"]
    #[inline(always)]
    pub const fn mcu1_log3(&self) -> &Mcu1Log3 {
        &self.mcu1_log3
    }
    #[doc = "0x11c - mcu1_log4 register"]
    #[inline(always)]
    pub const fn mcu1_log4(&self) -> &Mcu1Log4 {
        &self.mcu1_log4
    }
    #[doc = "0x120 - mcu1_log5 register"]
    #[inline(always)]
    pub const fn mcu1_log5(&self) -> &Mcu1Log5 {
        &self.mcu1_log5
    }
    #[doc = "0x200 - cpu_mbist register"]
    #[inline(always)]
    pub const fn cpu_mbist(&self) -> &CpuMbist {
        &self.cpu_mbist
    }
    #[doc = "0x208 - irom1_misr_dataout_0 register"]
    #[inline(always)]
    pub const fn irom1_misr_dataout_0(&self) -> &Irom1MisrDataout0 {
        &self.irom1_misr_dataout_0
    }
    #[doc = "0x20c - irom1_misr_dataout_1 register"]
    #[inline(always)]
    pub const fn irom1_misr_dataout_1(&self) -> &Irom1MisrDataout1 {
        &self.irom1_misr_dataout_1
    }
}
#[doc = "mcu_bus_cfg0 (rw) register accessor: mcu_bus_cfg0 register\n\nYou can [`read`](crate::Reg::read) this register and get [`mcu_bus_cfg0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mcu_bus_cfg0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcu_bus_cfg0`] module"]
#[doc(alias = "mcu_bus_cfg0")]
pub type McuBusCfg0 = crate::Reg<mcu_bus_cfg0::McuBusCfg0Spec>;
#[doc = "mcu_bus_cfg0 register"]
pub mod mcu_bus_cfg0;
#[doc = "mcu_bus_cfg1 (rw) register accessor: mcu_bus_cfg1 register\n\nYou can [`read`](crate::Reg::read) this register and get [`mcu_bus_cfg1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mcu_bus_cfg1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcu_bus_cfg1`] module"]
#[doc(alias = "mcu_bus_cfg1")]
pub type McuBusCfg1 = crate::Reg<mcu_bus_cfg1::McuBusCfg1Spec>;
#[doc = "mcu_bus_cfg1 register"]
pub mod mcu_bus_cfg1;
#[doc = "mcu_e907_rtc (rw) register accessor: mcu_e907_rtc register\n\nYou can [`read`](crate::Reg::read) this register and get [`mcu_e907_rtc::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mcu_e907_rtc::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcu_e907_rtc`] module"]
#[doc(alias = "mcu_e907_rtc")]
pub type McuE907Rtc = crate::Reg<mcu_e907_rtc::McuE907RtcSpec>;
#[doc = "mcu_e907_rtc register"]
pub mod mcu_e907_rtc;
#[doc = "mcu_cfg1 (rw) register accessor: mcu_cfg1 register\n\nYou can [`read`](crate::Reg::read) this register and get [`mcu_cfg1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mcu_cfg1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcu_cfg1`] module"]
#[doc(alias = "mcu_cfg1")]
pub type McuCfg1 = crate::Reg<mcu_cfg1::McuCfg1Spec>;
#[doc = "mcu_cfg1 register"]
pub mod mcu_cfg1;
#[doc = "mcu1_log1 (rw) register accessor: mcu1_log1 register\n\nYou can [`read`](crate::Reg::read) this register and get [`mcu1_log1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mcu1_log1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcu1_log1`] module"]
#[doc(alias = "mcu1_log1")]
pub type Mcu1Log1 = crate::Reg<mcu1_log1::Mcu1Log1Spec>;
#[doc = "mcu1_log1 register"]
pub mod mcu1_log1;
#[doc = "mcu1_log2 (rw) register accessor: mcu1_log2 register\n\nYou can [`read`](crate::Reg::read) this register and get [`mcu1_log2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mcu1_log2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcu1_log2`] module"]
#[doc(alias = "mcu1_log2")]
pub type Mcu1Log2 = crate::Reg<mcu1_log2::Mcu1Log2Spec>;
#[doc = "mcu1_log2 register"]
pub mod mcu1_log2;
#[doc = "mcu1_log3 (rw) register accessor: mcu1_log3 register\n\nYou can [`read`](crate::Reg::read) this register and get [`mcu1_log3::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mcu1_log3::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcu1_log3`] module"]
#[doc(alias = "mcu1_log3")]
pub type Mcu1Log3 = crate::Reg<mcu1_log3::Mcu1Log3Spec>;
#[doc = "mcu1_log3 register"]
pub mod mcu1_log3;
#[doc = "mcu1_log4 (rw) register accessor: mcu1_log4 register\n\nYou can [`read`](crate::Reg::read) this register and get [`mcu1_log4::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mcu1_log4::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcu1_log4`] module"]
#[doc(alias = "mcu1_log4")]
pub type Mcu1Log4 = crate::Reg<mcu1_log4::Mcu1Log4Spec>;
#[doc = "mcu1_log4 register"]
pub mod mcu1_log4;
#[doc = "mcu1_log5 (rw) register accessor: mcu1_log5 register\n\nYou can [`read`](crate::Reg::read) this register and get [`mcu1_log5::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mcu1_log5::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mcu1_log5`] module"]
#[doc(alias = "mcu1_log5")]
pub type Mcu1Log5 = crate::Reg<mcu1_log5::Mcu1Log5Spec>;
#[doc = "mcu1_log5 register"]
pub mod mcu1_log5;
#[doc = "cpu_mbist (rw) register accessor: cpu_mbist register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_mbist::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_mbist::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cpu_mbist`] module"]
#[doc(alias = "cpu_mbist")]
pub type CpuMbist = crate::Reg<cpu_mbist::CpuMbistSpec>;
#[doc = "cpu_mbist register"]
pub mod cpu_mbist;
#[doc = "irom1_misr_dataout_0 (rw) register accessor: irom1_misr_dataout_0 register\n\nYou can [`read`](crate::Reg::read) this register and get [`irom1_misr_dataout_0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`irom1_misr_dataout_0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@irom1_misr_dataout_0`] module"]
#[doc(alias = "irom1_misr_dataout_0")]
pub type Irom1MisrDataout0 = crate::Reg<irom1_misr_dataout_0::Irom1MisrDataout0Spec>;
#[doc = "irom1_misr_dataout_0 register"]
pub mod irom1_misr_dataout_0;
#[doc = "irom1_misr_dataout_1 (rw) register accessor: irom1_misr_dataout_1 register\n\nYou can [`read`](crate::Reg::read) this register and get [`irom1_misr_dataout_1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`irom1_misr_dataout_1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@irom1_misr_dataout_1`] module"]
#[doc(alias = "irom1_misr_dataout_1")]
pub type Irom1MisrDataout1 = crate::Reg<irom1_misr_dataout_1::Irom1MisrDataout1Spec>;
#[doc = "irom1_misr_dataout_1 register"]
pub mod irom1_misr_dataout_1;
