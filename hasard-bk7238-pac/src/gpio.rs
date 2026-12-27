#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    gpio_0_config: Gpio0Config,
    gpio_1_config: Gpio1Config,
    gpio_2_config: Gpio2Config,
    gpio_3_config: Gpio3Config,
    gpio_4_config: Gpio4Config,
    gpio_5_config: Gpio5Config,
    gpio_6_config: Gpio6Config,
    gpio_7_config: Gpio7Config,
    gpio_8_config: Gpio8Config,
    gpio_9_config: Gpio9Config,
    gpio_10_config: Gpio10Config,
    gpio_11_config: Gpio11Config,
    gpio_12_config: Gpio12Config,
    gpio_13_config: Gpio13Config,
    gpio_14_config: Gpio14Config,
    gpio_15_config: Gpio15Config,
    gpio_16_config: Gpio16Config,
    gpio_17_config: Gpio17Config,
    gpio_18_config: Gpio18Config,
    gpio_19_config: Gpio19Config,
    gpio_20_config: Gpio20Config,
    gpio_21_config: Gpio21Config,
    gpio_22_config: Gpio22Config,
    gpio_23_config: Gpio23Config,
    gpio_24_config: Gpio24Config,
    gpio_25_config: Gpio25Config,
    gpio_26_config: Gpio26Config,
    gpio_27_config: Gpio27Config,
    gpio_28_config: Gpio28Config,
    gpio_29_config: Gpio29Config,
    gpio_30_config: Gpio30Config,
    gpio_31_config: Gpio31Config,
    gpio_func_cfg: GpioFuncCfg,
    gpio_inten: GpioInten,
    gpio_intlv0: GpioIntlv0,
    gpio_intlv1: GpioIntlv1,
    gpio_intsta: GpioIntsta,
    _reserved37: [u8; 0x04],
    gpio_extral_int_cfg: GpioExtralIntCfg,
    gpio_detect: GpioDetect,
    gpio_enc_word: GpioEncWord,
    gpio_dbg_msg: GpioDbgMsg,
    gpio_dbg_mux: GpioDbgMux,
    gpio_dbg_cfg: GpioDbgCfg,
    gpio_dbg_report: GpioDbgReport,
    gpio_module_select: GpioModuleSelect,
    gpio_func_cfg_2: GpioFuncCfg2,
    gpio_func_cfg_3: GpioFuncCfg3,
    gpio_32_config: Gpio32Config,
    gpio_33_config: Gpio33Config,
    gpio_34_config: Gpio34Config,
    gpio_35_config: Gpio35Config,
    gpio_36_config: Gpio36Config,
    gpio_37_config: Gpio37Config,
    gpio_38_config: Gpio38Config,
    gpio_39_config: Gpio39Config,
    gpio_inten2: GpioInten2,
    gpio_intlv3: GpioIntlv3,
    gpio_intsta2: GpioIntsta2,
}
impl RegisterBlock {
    #[doc = "0x00 - gpio_0_config register"]
    #[inline(always)]
    pub const fn gpio_0_config(&self) -> &Gpio0Config {
        &self.gpio_0_config
    }
    #[doc = "0x04 - gpio_1_config register"]
    #[inline(always)]
    pub const fn gpio_1_config(&self) -> &Gpio1Config {
        &self.gpio_1_config
    }
    #[doc = "0x08 - gpio_2_config register"]
    #[inline(always)]
    pub const fn gpio_2_config(&self) -> &Gpio2Config {
        &self.gpio_2_config
    }
    #[doc = "0x0c - gpio_3_config register"]
    #[inline(always)]
    pub const fn gpio_3_config(&self) -> &Gpio3Config {
        &self.gpio_3_config
    }
    #[doc = "0x10 - gpio_4_config register"]
    #[inline(always)]
    pub const fn gpio_4_config(&self) -> &Gpio4Config {
        &self.gpio_4_config
    }
    #[doc = "0x14 - gpio_5_config register"]
    #[inline(always)]
    pub const fn gpio_5_config(&self) -> &Gpio5Config {
        &self.gpio_5_config
    }
    #[doc = "0x18 - gpio_6_config register"]
    #[inline(always)]
    pub const fn gpio_6_config(&self) -> &Gpio6Config {
        &self.gpio_6_config
    }
    #[doc = "0x1c - gpio_7_config register"]
    #[inline(always)]
    pub const fn gpio_7_config(&self) -> &Gpio7Config {
        &self.gpio_7_config
    }
    #[doc = "0x20 - gpio_8_config register"]
    #[inline(always)]
    pub const fn gpio_8_config(&self) -> &Gpio8Config {
        &self.gpio_8_config
    }
    #[doc = "0x24 - gpio_9_config register"]
    #[inline(always)]
    pub const fn gpio_9_config(&self) -> &Gpio9Config {
        &self.gpio_9_config
    }
    #[doc = "0x28 - gpio_10_config register"]
    #[inline(always)]
    pub const fn gpio_10_config(&self) -> &Gpio10Config {
        &self.gpio_10_config
    }
    #[doc = "0x2c - gpio_11_config register"]
    #[inline(always)]
    pub const fn gpio_11_config(&self) -> &Gpio11Config {
        &self.gpio_11_config
    }
    #[doc = "0x30 - gpio_12_config register"]
    #[inline(always)]
    pub const fn gpio_12_config(&self) -> &Gpio12Config {
        &self.gpio_12_config
    }
    #[doc = "0x34 - gpio_13_config register"]
    #[inline(always)]
    pub const fn gpio_13_config(&self) -> &Gpio13Config {
        &self.gpio_13_config
    }
    #[doc = "0x38 - gpio_14_config register"]
    #[inline(always)]
    pub const fn gpio_14_config(&self) -> &Gpio14Config {
        &self.gpio_14_config
    }
    #[doc = "0x3c - gpio_15_config register"]
    #[inline(always)]
    pub const fn gpio_15_config(&self) -> &Gpio15Config {
        &self.gpio_15_config
    }
    #[doc = "0x40 - gpio_16_config register"]
    #[inline(always)]
    pub const fn gpio_16_config(&self) -> &Gpio16Config {
        &self.gpio_16_config
    }
    #[doc = "0x44 - gpio_17_config register"]
    #[inline(always)]
    pub const fn gpio_17_config(&self) -> &Gpio17Config {
        &self.gpio_17_config
    }
    #[doc = "0x48 - gpio_18_config register"]
    #[inline(always)]
    pub const fn gpio_18_config(&self) -> &Gpio18Config {
        &self.gpio_18_config
    }
    #[doc = "0x4c - gpio_19_config register"]
    #[inline(always)]
    pub const fn gpio_19_config(&self) -> &Gpio19Config {
        &self.gpio_19_config
    }
    #[doc = "0x50 - gpio_20_config register"]
    #[inline(always)]
    pub const fn gpio_20_config(&self) -> &Gpio20Config {
        &self.gpio_20_config
    }
    #[doc = "0x54 - gpio_21_config register"]
    #[inline(always)]
    pub const fn gpio_21_config(&self) -> &Gpio21Config {
        &self.gpio_21_config
    }
    #[doc = "0x58 - gpio_22_config register"]
    #[inline(always)]
    pub const fn gpio_22_config(&self) -> &Gpio22Config {
        &self.gpio_22_config
    }
    #[doc = "0x5c - gpio_23_config register"]
    #[inline(always)]
    pub const fn gpio_23_config(&self) -> &Gpio23Config {
        &self.gpio_23_config
    }
    #[doc = "0x60 - gpio_24_config register"]
    #[inline(always)]
    pub const fn gpio_24_config(&self) -> &Gpio24Config {
        &self.gpio_24_config
    }
    #[doc = "0x64 - gpio_25_config register"]
    #[inline(always)]
    pub const fn gpio_25_config(&self) -> &Gpio25Config {
        &self.gpio_25_config
    }
    #[doc = "0x68 - gpio_26_config register"]
    #[inline(always)]
    pub const fn gpio_26_config(&self) -> &Gpio26Config {
        &self.gpio_26_config
    }
    #[doc = "0x6c - gpio_27_config register"]
    #[inline(always)]
    pub const fn gpio_27_config(&self) -> &Gpio27Config {
        &self.gpio_27_config
    }
    #[doc = "0x70 - gpio_28_config register"]
    #[inline(always)]
    pub const fn gpio_28_config(&self) -> &Gpio28Config {
        &self.gpio_28_config
    }
    #[doc = "0x74 - gpio_29_config register"]
    #[inline(always)]
    pub const fn gpio_29_config(&self) -> &Gpio29Config {
        &self.gpio_29_config
    }
    #[doc = "0x78 - gpio_30_config register"]
    #[inline(always)]
    pub const fn gpio_30_config(&self) -> &Gpio30Config {
        &self.gpio_30_config
    }
    #[doc = "0x7c - gpio_31_config register"]
    #[inline(always)]
    pub const fn gpio_31_config(&self) -> &Gpio31Config {
        &self.gpio_31_config
    }
    #[doc = "0x80 - gpio_func_cfg register"]
    #[inline(always)]
    pub const fn gpio_func_cfg(&self) -> &GpioFuncCfg {
        &self.gpio_func_cfg
    }
    #[doc = "0x84 - gpio_inten register"]
    #[inline(always)]
    pub const fn gpio_inten(&self) -> &GpioInten {
        &self.gpio_inten
    }
    #[doc = "0x88 - gpio_intlv0 register"]
    #[inline(always)]
    pub const fn gpio_intlv0(&self) -> &GpioIntlv0 {
        &self.gpio_intlv0
    }
    #[doc = "0x8c - gpio_intlv1 register"]
    #[inline(always)]
    pub const fn gpio_intlv1(&self) -> &GpioIntlv1 {
        &self.gpio_intlv1
    }
    #[doc = "0x90 - gpio_intsta register"]
    #[inline(always)]
    pub const fn gpio_intsta(&self) -> &GpioIntsta {
        &self.gpio_intsta
    }
    #[doc = "0x98 - gpio_extral_int_cfg register"]
    #[inline(always)]
    pub const fn gpio_extral_int_cfg(&self) -> &GpioExtralIntCfg {
        &self.gpio_extral_int_cfg
    }
    #[doc = "0x9c - gpio_detect register"]
    #[inline(always)]
    pub const fn gpio_detect(&self) -> &GpioDetect {
        &self.gpio_detect
    }
    #[doc = "0xa0 - gpio_enc_word register"]
    #[inline(always)]
    pub const fn gpio_enc_word(&self) -> &GpioEncWord {
        &self.gpio_enc_word
    }
    #[doc = "0xa4 - gpio_dbg_msg register"]
    #[inline(always)]
    pub const fn gpio_dbg_msg(&self) -> &GpioDbgMsg {
        &self.gpio_dbg_msg
    }
    #[doc = "0xa8 - gpio_dbg_mux register"]
    #[inline(always)]
    pub const fn gpio_dbg_mux(&self) -> &GpioDbgMux {
        &self.gpio_dbg_mux
    }
    #[doc = "0xac - gpio_dbg_cfg register"]
    #[inline(always)]
    pub const fn gpio_dbg_cfg(&self) -> &GpioDbgCfg {
        &self.gpio_dbg_cfg
    }
    #[doc = "0xb0 - gpio_dbg_report register"]
    #[inline(always)]
    pub const fn gpio_dbg_report(&self) -> &GpioDbgReport {
        &self.gpio_dbg_report
    }
    #[doc = "0xb4 - gpio_module_select register"]
    #[inline(always)]
    pub const fn gpio_module_select(&self) -> &GpioModuleSelect {
        &self.gpio_module_select
    }
    #[doc = "0xb8 - gpio_func_cfg_2 register"]
    #[inline(always)]
    pub const fn gpio_func_cfg_2(&self) -> &GpioFuncCfg2 {
        &self.gpio_func_cfg_2
    }
    #[doc = "0xbc - gpio_func_cfg_3 register"]
    #[inline(always)]
    pub const fn gpio_func_cfg_3(&self) -> &GpioFuncCfg3 {
        &self.gpio_func_cfg_3
    }
    #[doc = "0xc0 - gpio_32_config register"]
    #[inline(always)]
    pub const fn gpio_32_config(&self) -> &Gpio32Config {
        &self.gpio_32_config
    }
    #[doc = "0xc4 - gpio_33_config register"]
    #[inline(always)]
    pub const fn gpio_33_config(&self) -> &Gpio33Config {
        &self.gpio_33_config
    }
    #[doc = "0xc8 - gpio_34_config register"]
    #[inline(always)]
    pub const fn gpio_34_config(&self) -> &Gpio34Config {
        &self.gpio_34_config
    }
    #[doc = "0xcc - gpio_35_config register"]
    #[inline(always)]
    pub const fn gpio_35_config(&self) -> &Gpio35Config {
        &self.gpio_35_config
    }
    #[doc = "0xd0 - gpio_36_config register"]
    #[inline(always)]
    pub const fn gpio_36_config(&self) -> &Gpio36Config {
        &self.gpio_36_config
    }
    #[doc = "0xd4 - gpio_37_config register"]
    #[inline(always)]
    pub const fn gpio_37_config(&self) -> &Gpio37Config {
        &self.gpio_37_config
    }
    #[doc = "0xd8 - gpio_38_config register"]
    #[inline(always)]
    pub const fn gpio_38_config(&self) -> &Gpio38Config {
        &self.gpio_38_config
    }
    #[doc = "0xdc - gpio_39_config register"]
    #[inline(always)]
    pub const fn gpio_39_config(&self) -> &Gpio39Config {
        &self.gpio_39_config
    }
    #[doc = "0xe0 - gpio_inten2 register"]
    #[inline(always)]
    pub const fn gpio_inten2(&self) -> &GpioInten2 {
        &self.gpio_inten2
    }
    #[doc = "0xe4 - gpio_intlv3 register"]
    #[inline(always)]
    pub const fn gpio_intlv3(&self) -> &GpioIntlv3 {
        &self.gpio_intlv3
    }
    #[doc = "0xe8 - gpio_intsta2 register"]
    #[inline(always)]
    pub const fn gpio_intsta2(&self) -> &GpioIntsta2 {
        &self.gpio_intsta2
    }
}
#[doc = "gpio_0_config (rw) register accessor: gpio_0_config register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_0_config::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_0_config::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_0_config`] module"]
#[doc(alias = "gpio_0_config")]
pub type Gpio0Config = crate::Reg<gpio_0_config::Gpio0ConfigSpec>;
#[doc = "gpio_0_config register"]
pub mod gpio_0_config;
#[doc = "gpio_1_config (rw) register accessor: gpio_1_config register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_1_config::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_1_config::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_1_config`] module"]
#[doc(alias = "gpio_1_config")]
pub type Gpio1Config = crate::Reg<gpio_1_config::Gpio1ConfigSpec>;
#[doc = "gpio_1_config register"]
pub mod gpio_1_config;
#[doc = "gpio_2_config (rw) register accessor: gpio_2_config register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_2_config::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_2_config::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_2_config`] module"]
#[doc(alias = "gpio_2_config")]
pub type Gpio2Config = crate::Reg<gpio_2_config::Gpio2ConfigSpec>;
#[doc = "gpio_2_config register"]
pub mod gpio_2_config;
#[doc = "gpio_3_config (rw) register accessor: gpio_3_config register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_3_config::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_3_config::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_3_config`] module"]
#[doc(alias = "gpio_3_config")]
pub type Gpio3Config = crate::Reg<gpio_3_config::Gpio3ConfigSpec>;
#[doc = "gpio_3_config register"]
pub mod gpio_3_config;
#[doc = "gpio_4_config (rw) register accessor: gpio_4_config register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_4_config::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_4_config::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_4_config`] module"]
#[doc(alias = "gpio_4_config")]
pub type Gpio4Config = crate::Reg<gpio_4_config::Gpio4ConfigSpec>;
#[doc = "gpio_4_config register"]
pub mod gpio_4_config;
#[doc = "gpio_5_config (rw) register accessor: gpio_5_config register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_5_config::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_5_config::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_5_config`] module"]
#[doc(alias = "gpio_5_config")]
pub type Gpio5Config = crate::Reg<gpio_5_config::Gpio5ConfigSpec>;
#[doc = "gpio_5_config register"]
pub mod gpio_5_config;
#[doc = "gpio_6_config (rw) register accessor: gpio_6_config register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_6_config::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_6_config::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_6_config`] module"]
#[doc(alias = "gpio_6_config")]
pub type Gpio6Config = crate::Reg<gpio_6_config::Gpio6ConfigSpec>;
#[doc = "gpio_6_config register"]
pub mod gpio_6_config;
#[doc = "gpio_7_config (rw) register accessor: gpio_7_config register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_7_config::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_7_config::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_7_config`] module"]
#[doc(alias = "gpio_7_config")]
pub type Gpio7Config = crate::Reg<gpio_7_config::Gpio7ConfigSpec>;
#[doc = "gpio_7_config register"]
pub mod gpio_7_config;
#[doc = "gpio_8_config (rw) register accessor: gpio_8_config register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_8_config::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_8_config::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_8_config`] module"]
#[doc(alias = "gpio_8_config")]
pub type Gpio8Config = crate::Reg<gpio_8_config::Gpio8ConfigSpec>;
#[doc = "gpio_8_config register"]
pub mod gpio_8_config;
#[doc = "gpio_9_config (rw) register accessor: gpio_9_config register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_9_config::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_9_config::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_9_config`] module"]
#[doc(alias = "gpio_9_config")]
pub type Gpio9Config = crate::Reg<gpio_9_config::Gpio9ConfigSpec>;
#[doc = "gpio_9_config register"]
pub mod gpio_9_config;
#[doc = "gpio_10_config (rw) register accessor: gpio_10_config register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_10_config::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_10_config::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_10_config`] module"]
#[doc(alias = "gpio_10_config")]
pub type Gpio10Config = crate::Reg<gpio_10_config::Gpio10ConfigSpec>;
#[doc = "gpio_10_config register"]
pub mod gpio_10_config;
#[doc = "gpio_11_config (rw) register accessor: gpio_11_config register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_11_config::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_11_config::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_11_config`] module"]
#[doc(alias = "gpio_11_config")]
pub type Gpio11Config = crate::Reg<gpio_11_config::Gpio11ConfigSpec>;
#[doc = "gpio_11_config register"]
pub mod gpio_11_config;
#[doc = "gpio_12_config (rw) register accessor: gpio_12_config register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_12_config::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_12_config::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_12_config`] module"]
#[doc(alias = "gpio_12_config")]
pub type Gpio12Config = crate::Reg<gpio_12_config::Gpio12ConfigSpec>;
#[doc = "gpio_12_config register"]
pub mod gpio_12_config;
#[doc = "gpio_13_config (rw) register accessor: gpio_13_config register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_13_config::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_13_config::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_13_config`] module"]
#[doc(alias = "gpio_13_config")]
pub type Gpio13Config = crate::Reg<gpio_13_config::Gpio13ConfigSpec>;
#[doc = "gpio_13_config register"]
pub mod gpio_13_config;
#[doc = "gpio_14_config (rw) register accessor: gpio_14_config register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_14_config::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_14_config::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_14_config`] module"]
#[doc(alias = "gpio_14_config")]
pub type Gpio14Config = crate::Reg<gpio_14_config::Gpio14ConfigSpec>;
#[doc = "gpio_14_config register"]
pub mod gpio_14_config;
#[doc = "gpio_15_config (rw) register accessor: gpio_15_config register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_15_config::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_15_config::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_15_config`] module"]
#[doc(alias = "gpio_15_config")]
pub type Gpio15Config = crate::Reg<gpio_15_config::Gpio15ConfigSpec>;
#[doc = "gpio_15_config register"]
pub mod gpio_15_config;
#[doc = "gpio_16_config (rw) register accessor: gpio_16_config register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_16_config::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_16_config::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_16_config`] module"]
#[doc(alias = "gpio_16_config")]
pub type Gpio16Config = crate::Reg<gpio_16_config::Gpio16ConfigSpec>;
#[doc = "gpio_16_config register"]
pub mod gpio_16_config;
#[doc = "gpio_17_config (rw) register accessor: gpio_17_config register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_17_config::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_17_config::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_17_config`] module"]
#[doc(alias = "gpio_17_config")]
pub type Gpio17Config = crate::Reg<gpio_17_config::Gpio17ConfigSpec>;
#[doc = "gpio_17_config register"]
pub mod gpio_17_config;
#[doc = "gpio_18_config (rw) register accessor: gpio_18_config register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_18_config::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_18_config::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_18_config`] module"]
#[doc(alias = "gpio_18_config")]
pub type Gpio18Config = crate::Reg<gpio_18_config::Gpio18ConfigSpec>;
#[doc = "gpio_18_config register"]
pub mod gpio_18_config;
#[doc = "gpio_19_config (rw) register accessor: gpio_19_config register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_19_config::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_19_config::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_19_config`] module"]
#[doc(alias = "gpio_19_config")]
pub type Gpio19Config = crate::Reg<gpio_19_config::Gpio19ConfigSpec>;
#[doc = "gpio_19_config register"]
pub mod gpio_19_config;
#[doc = "gpio_20_config (rw) register accessor: gpio_20_config register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_20_config::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_20_config::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_20_config`] module"]
#[doc(alias = "gpio_20_config")]
pub type Gpio20Config = crate::Reg<gpio_20_config::Gpio20ConfigSpec>;
#[doc = "gpio_20_config register"]
pub mod gpio_20_config;
#[doc = "gpio_21_config (rw) register accessor: gpio_21_config register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_21_config::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_21_config::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_21_config`] module"]
#[doc(alias = "gpio_21_config")]
pub type Gpio21Config = crate::Reg<gpio_21_config::Gpio21ConfigSpec>;
#[doc = "gpio_21_config register"]
pub mod gpio_21_config;
#[doc = "gpio_22_config (rw) register accessor: gpio_22_config register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_22_config::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_22_config::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_22_config`] module"]
#[doc(alias = "gpio_22_config")]
pub type Gpio22Config = crate::Reg<gpio_22_config::Gpio22ConfigSpec>;
#[doc = "gpio_22_config register"]
pub mod gpio_22_config;
#[doc = "gpio_23_config (rw) register accessor: gpio_23_config register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_23_config::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_23_config::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_23_config`] module"]
#[doc(alias = "gpio_23_config")]
pub type Gpio23Config = crate::Reg<gpio_23_config::Gpio23ConfigSpec>;
#[doc = "gpio_23_config register"]
pub mod gpio_23_config;
#[doc = "gpio_24_config (rw) register accessor: gpio_24_config register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_24_config::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_24_config::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_24_config`] module"]
#[doc(alias = "gpio_24_config")]
pub type Gpio24Config = crate::Reg<gpio_24_config::Gpio24ConfigSpec>;
#[doc = "gpio_24_config register"]
pub mod gpio_24_config;
#[doc = "gpio_25_config (rw) register accessor: gpio_25_config register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_25_config::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_25_config::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_25_config`] module"]
#[doc(alias = "gpio_25_config")]
pub type Gpio25Config = crate::Reg<gpio_25_config::Gpio25ConfigSpec>;
#[doc = "gpio_25_config register"]
pub mod gpio_25_config;
#[doc = "gpio_26_config (rw) register accessor: gpio_26_config register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_26_config::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_26_config::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_26_config`] module"]
#[doc(alias = "gpio_26_config")]
pub type Gpio26Config = crate::Reg<gpio_26_config::Gpio26ConfigSpec>;
#[doc = "gpio_26_config register"]
pub mod gpio_26_config;
#[doc = "gpio_27_config (rw) register accessor: gpio_27_config register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_27_config::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_27_config::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_27_config`] module"]
#[doc(alias = "gpio_27_config")]
pub type Gpio27Config = crate::Reg<gpio_27_config::Gpio27ConfigSpec>;
#[doc = "gpio_27_config register"]
pub mod gpio_27_config;
#[doc = "gpio_28_config (rw) register accessor: gpio_28_config register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_28_config::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_28_config::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_28_config`] module"]
#[doc(alias = "gpio_28_config")]
pub type Gpio28Config = crate::Reg<gpio_28_config::Gpio28ConfigSpec>;
#[doc = "gpio_28_config register"]
pub mod gpio_28_config;
#[doc = "gpio_29_config (rw) register accessor: gpio_29_config register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_29_config::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_29_config::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_29_config`] module"]
#[doc(alias = "gpio_29_config")]
pub type Gpio29Config = crate::Reg<gpio_29_config::Gpio29ConfigSpec>;
#[doc = "gpio_29_config register"]
pub mod gpio_29_config;
#[doc = "gpio_30_config (rw) register accessor: gpio_30_config register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_30_config::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_30_config::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_30_config`] module"]
#[doc(alias = "gpio_30_config")]
pub type Gpio30Config = crate::Reg<gpio_30_config::Gpio30ConfigSpec>;
#[doc = "gpio_30_config register"]
pub mod gpio_30_config;
#[doc = "gpio_31_config (rw) register accessor: gpio_31_config register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_31_config::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_31_config::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_31_config`] module"]
#[doc(alias = "gpio_31_config")]
pub type Gpio31Config = crate::Reg<gpio_31_config::Gpio31ConfigSpec>;
#[doc = "gpio_31_config register"]
pub mod gpio_31_config;
#[doc = "gpio_func_cfg (rw) register accessor: gpio_func_cfg register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_func_cfg::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_func_cfg::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_func_cfg`] module"]
#[doc(alias = "gpio_func_cfg")]
pub type GpioFuncCfg = crate::Reg<gpio_func_cfg::GpioFuncCfgSpec>;
#[doc = "gpio_func_cfg register"]
pub mod gpio_func_cfg;
#[doc = "gpio_inten (rw) register accessor: gpio_inten register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_inten::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_inten::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_inten`] module"]
#[doc(alias = "gpio_inten")]
pub type GpioInten = crate::Reg<gpio_inten::GpioIntenSpec>;
#[doc = "gpio_inten register"]
pub mod gpio_inten;
#[doc = "gpio_intlv0 (rw) register accessor: gpio_intlv0 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_intlv0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_intlv0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_intlv0`] module"]
#[doc(alias = "gpio_intlv0")]
pub type GpioIntlv0 = crate::Reg<gpio_intlv0::GpioIntlv0Spec>;
#[doc = "gpio_intlv0 register"]
pub mod gpio_intlv0;
#[doc = "gpio_intlv1 (rw) register accessor: gpio_intlv1 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_intlv1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_intlv1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_intlv1`] module"]
#[doc(alias = "gpio_intlv1")]
pub type GpioIntlv1 = crate::Reg<gpio_intlv1::GpioIntlv1Spec>;
#[doc = "gpio_intlv1 register"]
pub mod gpio_intlv1;
#[doc = "gpio_intsta (rw) register accessor: gpio_intsta register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_intsta::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_intsta::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_intsta`] module"]
#[doc(alias = "gpio_intsta")]
pub type GpioIntsta = crate::Reg<gpio_intsta::GpioIntstaSpec>;
#[doc = "gpio_intsta register"]
pub mod gpio_intsta;
#[doc = "gpio_extral_int_cfg (rw) register accessor: gpio_extral_int_cfg register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_extral_int_cfg::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_extral_int_cfg::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_extral_int_cfg`] module"]
#[doc(alias = "gpio_extral_int_cfg")]
pub type GpioExtralIntCfg = crate::Reg<gpio_extral_int_cfg::GpioExtralIntCfgSpec>;
#[doc = "gpio_extral_int_cfg register"]
pub mod gpio_extral_int_cfg;
#[doc = "gpio_detect (rw) register accessor: gpio_detect register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_detect::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_detect::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_detect`] module"]
#[doc(alias = "gpio_detect")]
pub type GpioDetect = crate::Reg<gpio_detect::GpioDetectSpec>;
#[doc = "gpio_detect register"]
pub mod gpio_detect;
#[doc = "gpio_enc_word (rw) register accessor: gpio_enc_word register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_enc_word::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_enc_word::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_enc_word`] module"]
#[doc(alias = "gpio_enc_word")]
pub type GpioEncWord = crate::Reg<gpio_enc_word::GpioEncWordSpec>;
#[doc = "gpio_enc_word register"]
pub mod gpio_enc_word;
#[doc = "gpio_dbg_msg (rw) register accessor: gpio_dbg_msg register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_dbg_msg::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_dbg_msg::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_dbg_msg`] module"]
#[doc(alias = "gpio_dbg_msg")]
pub type GpioDbgMsg = crate::Reg<gpio_dbg_msg::GpioDbgMsgSpec>;
#[doc = "gpio_dbg_msg register"]
pub mod gpio_dbg_msg;
#[doc = "gpio_dbg_mux (rw) register accessor: gpio_dbg_mux register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_dbg_mux::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_dbg_mux::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_dbg_mux`] module"]
#[doc(alias = "gpio_dbg_mux")]
pub type GpioDbgMux = crate::Reg<gpio_dbg_mux::GpioDbgMuxSpec>;
#[doc = "gpio_dbg_mux register"]
pub mod gpio_dbg_mux;
#[doc = "gpio_dbg_cfg (rw) register accessor: gpio_dbg_cfg register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_dbg_cfg::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_dbg_cfg::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_dbg_cfg`] module"]
#[doc(alias = "gpio_dbg_cfg")]
pub type GpioDbgCfg = crate::Reg<gpio_dbg_cfg::GpioDbgCfgSpec>;
#[doc = "gpio_dbg_cfg register"]
pub mod gpio_dbg_cfg;
#[doc = "gpio_dbg_report (rw) register accessor: gpio_dbg_report register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_dbg_report::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_dbg_report::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_dbg_report`] module"]
#[doc(alias = "gpio_dbg_report")]
pub type GpioDbgReport = crate::Reg<gpio_dbg_report::GpioDbgReportSpec>;
#[doc = "gpio_dbg_report register"]
pub mod gpio_dbg_report;
#[doc = "gpio_module_select (rw) register accessor: gpio_module_select register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_module_select::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_module_select::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_module_select`] module"]
#[doc(alias = "gpio_module_select")]
pub type GpioModuleSelect = crate::Reg<gpio_module_select::GpioModuleSelectSpec>;
#[doc = "gpio_module_select register"]
pub mod gpio_module_select;
#[doc = "gpio_func_cfg_2 (rw) register accessor: gpio_func_cfg_2 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_func_cfg_2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_func_cfg_2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_func_cfg_2`] module"]
#[doc(alias = "gpio_func_cfg_2")]
pub type GpioFuncCfg2 = crate::Reg<gpio_func_cfg_2::GpioFuncCfg2Spec>;
#[doc = "gpio_func_cfg_2 register"]
pub mod gpio_func_cfg_2;
#[doc = "gpio_func_cfg_3 (rw) register accessor: gpio_func_cfg_3 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_func_cfg_3::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_func_cfg_3::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_func_cfg_3`] module"]
#[doc(alias = "gpio_func_cfg_3")]
pub type GpioFuncCfg3 = crate::Reg<gpio_func_cfg_3::GpioFuncCfg3Spec>;
#[doc = "gpio_func_cfg_3 register"]
pub mod gpio_func_cfg_3;
#[doc = "gpio_32_config (rw) register accessor: gpio_32_config register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_32_config::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_32_config::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_32_config`] module"]
#[doc(alias = "gpio_32_config")]
pub type Gpio32Config = crate::Reg<gpio_32_config::Gpio32ConfigSpec>;
#[doc = "gpio_32_config register"]
pub mod gpio_32_config;
#[doc = "gpio_33_config (rw) register accessor: gpio_33_config register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_33_config::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_33_config::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_33_config`] module"]
#[doc(alias = "gpio_33_config")]
pub type Gpio33Config = crate::Reg<gpio_33_config::Gpio33ConfigSpec>;
#[doc = "gpio_33_config register"]
pub mod gpio_33_config;
#[doc = "gpio_34_config (rw) register accessor: gpio_34_config register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_34_config::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_34_config::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_34_config`] module"]
#[doc(alias = "gpio_34_config")]
pub type Gpio34Config = crate::Reg<gpio_34_config::Gpio34ConfigSpec>;
#[doc = "gpio_34_config register"]
pub mod gpio_34_config;
#[doc = "gpio_35_config (rw) register accessor: gpio_35_config register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_35_config::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_35_config::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_35_config`] module"]
#[doc(alias = "gpio_35_config")]
pub type Gpio35Config = crate::Reg<gpio_35_config::Gpio35ConfigSpec>;
#[doc = "gpio_35_config register"]
pub mod gpio_35_config;
#[doc = "gpio_36_config (rw) register accessor: gpio_36_config register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_36_config::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_36_config::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_36_config`] module"]
#[doc(alias = "gpio_36_config")]
pub type Gpio36Config = crate::Reg<gpio_36_config::Gpio36ConfigSpec>;
#[doc = "gpio_36_config register"]
pub mod gpio_36_config;
#[doc = "gpio_37_config (rw) register accessor: gpio_37_config register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_37_config::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_37_config::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_37_config`] module"]
#[doc(alias = "gpio_37_config")]
pub type Gpio37Config = crate::Reg<gpio_37_config::Gpio37ConfigSpec>;
#[doc = "gpio_37_config register"]
pub mod gpio_37_config;
#[doc = "gpio_38_config (rw) register accessor: gpio_38_config register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_38_config::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_38_config::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_38_config`] module"]
#[doc(alias = "gpio_38_config")]
pub type Gpio38Config = crate::Reg<gpio_38_config::Gpio38ConfigSpec>;
#[doc = "gpio_38_config register"]
pub mod gpio_38_config;
#[doc = "gpio_39_config (rw) register accessor: gpio_39_config register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_39_config::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_39_config::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_39_config`] module"]
#[doc(alias = "gpio_39_config")]
pub type Gpio39Config = crate::Reg<gpio_39_config::Gpio39ConfigSpec>;
#[doc = "gpio_39_config register"]
pub mod gpio_39_config;
#[doc = "gpio_inten2 (rw) register accessor: gpio_inten2 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_inten2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_inten2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_inten2`] module"]
#[doc(alias = "gpio_inten2")]
pub type GpioInten2 = crate::Reg<gpio_inten2::GpioInten2Spec>;
#[doc = "gpio_inten2 register"]
pub mod gpio_inten2;
#[doc = "gpio_intlv3 (rw) register accessor: gpio_intlv3 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_intlv3::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_intlv3::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_intlv3`] module"]
#[doc(alias = "gpio_intlv3")]
pub type GpioIntlv3 = crate::Reg<gpio_intlv3::GpioIntlv3Spec>;
#[doc = "gpio_intlv3 register"]
pub mod gpio_intlv3;
#[doc = "gpio_intsta2 (rw) register accessor: gpio_intsta2 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_intsta2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_intsta2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio_intsta2`] module"]
#[doc(alias = "gpio_intsta2")]
pub type GpioIntsta2 = crate::Reg<gpio_intsta2::GpioIntsta2Spec>;
#[doc = "gpio_intsta2 register"]
pub mod gpio_intsta2;
