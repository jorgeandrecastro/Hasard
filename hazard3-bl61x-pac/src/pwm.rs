#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    interrupt_config: InterruptConfig,
    _reserved1: [u8; 0x3c],
    pwm_mc0_config0: PwmMc0Config0,
    pwm_mc0_config1: PwmMc0Config1,
    pwm_mc0_period: PwmMc0Period,
    pwm_mc0_dead_time: PwmMc0DeadTime,
    pwm_mc0_ch0_thre: PwmMc0Ch0Thre,
    pwm_mc0_ch1_thre: PwmMc0Ch1Thre,
    pwm_mc0_ch2_thre: PwmMc0Ch2Thre,
    pwm_mc0_ch3_thre: PwmMc0Ch3Thre,
    pwm_mc0_int_sts: PwmMc0IntSts,
    pwm_mc0_int_mask: PwmMc0IntMask,
    pwm_mc0_int_clear: PwmMc0IntClear,
    pwm_mc0_int_en: PwmMc0IntEn,
}
impl RegisterBlock {
    #[doc = "0x00 - Interrupt state and clear register"]
    #[inline(always)]
    pub const fn interrupt_config(&self) -> &InterruptConfig {
        &self.interrupt_config
    }
    #[doc = "0x40 - pwm_mc0_config0 (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn pwm_mc0_config0(&self) -> &PwmMc0Config0 {
        &self.pwm_mc0_config0
    }
    #[doc = "0x44 - pwm_mc0_config1 (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn pwm_mc0_config1(&self) -> &PwmMc0Config1 {
        &self.pwm_mc0_config1
    }
    #[doc = "0x48 - pwm_mc0_period (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn pwm_mc0_period(&self) -> &PwmMc0Period {
        &self.pwm_mc0_period
    }
    #[doc = "0x4c - pwm_mc0_dead_time (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn pwm_mc0_dead_time(&self) -> &PwmMc0DeadTime {
        &self.pwm_mc0_dead_time
    }
    #[doc = "0x50 - pwm_mc0_ch0_thre (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn pwm_mc0_ch0_thre(&self) -> &PwmMc0Ch0Thre {
        &self.pwm_mc0_ch0_thre
    }
    #[doc = "0x54 - pwm_mc0_ch1_thre (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn pwm_mc0_ch1_thre(&self) -> &PwmMc0Ch1Thre {
        &self.pwm_mc0_ch1_thre
    }
    #[doc = "0x58 - pwm_mc0_ch2_thre (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn pwm_mc0_ch2_thre(&self) -> &PwmMc0Ch2Thre {
        &self.pwm_mc0_ch2_thre
    }
    #[doc = "0x5c - pwm_mc0_ch3_thre (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn pwm_mc0_ch3_thre(&self) -> &PwmMc0Ch3Thre {
        &self.pwm_mc0_ch3_thre
    }
    #[doc = "0x60 - pwm_mc0_int_sts (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn pwm_mc0_int_sts(&self) -> &PwmMc0IntSts {
        &self.pwm_mc0_int_sts
    }
    #[doc = "0x64 - pwm_mc0_int_mask (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn pwm_mc0_int_mask(&self) -> &PwmMc0IntMask {
        &self.pwm_mc0_int_mask
    }
    #[doc = "0x68 - pwm_mc0_int_clear (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn pwm_mc0_int_clear(&self) -> &PwmMc0IntClear {
        &self.pwm_mc0_int_clear
    }
    #[doc = "0x6c - pwm_mc0_int_en (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn pwm_mc0_int_en(&self) -> &PwmMc0IntEn {
        &self.pwm_mc0_int_en
    }
}
#[doc = "interrupt_config (rw) register accessor: Interrupt state and clear register\n\nYou can [`read`](crate::Reg::read) this register and get [`interrupt_config::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`interrupt_config::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@interrupt_config`] module"]
#[doc(alias = "interrupt_config")]
pub type InterruptConfig = crate::Reg<interrupt_config::InterruptConfigSpec>;
#[doc = "Interrupt state and clear register"]
pub mod interrupt_config;
#[doc = "pwm_mc0_config0 (rw) register accessor: pwm_mc0_config0 (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`pwm_mc0_config0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwm_mc0_config0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pwm_mc0_config0`] module"]
#[doc(alias = "pwm_mc0_config0")]
pub type PwmMc0Config0 = crate::Reg<pwm_mc0_config0::PwmMc0Config0Spec>;
#[doc = "pwm_mc0_config0 (from bouffalo_sdk lhal)"]
pub mod pwm_mc0_config0;
#[doc = "pwm_mc0_config1 (rw) register accessor: pwm_mc0_config1 (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`pwm_mc0_config1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwm_mc0_config1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pwm_mc0_config1`] module"]
#[doc(alias = "pwm_mc0_config1")]
pub type PwmMc0Config1 = crate::Reg<pwm_mc0_config1::PwmMc0Config1Spec>;
#[doc = "pwm_mc0_config1 (from bouffalo_sdk lhal)"]
pub mod pwm_mc0_config1;
#[doc = "pwm_mc0_period (rw) register accessor: pwm_mc0_period (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`pwm_mc0_period::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwm_mc0_period::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pwm_mc0_period`] module"]
#[doc(alias = "pwm_mc0_period")]
pub type PwmMc0Period = crate::Reg<pwm_mc0_period::PwmMc0PeriodSpec>;
#[doc = "pwm_mc0_period (from bouffalo_sdk lhal)"]
pub mod pwm_mc0_period;
#[doc = "pwm_mc0_dead_time (rw) register accessor: pwm_mc0_dead_time (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`pwm_mc0_dead_time::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwm_mc0_dead_time::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pwm_mc0_dead_time`] module"]
#[doc(alias = "pwm_mc0_dead_time")]
pub type PwmMc0DeadTime = crate::Reg<pwm_mc0_dead_time::PwmMc0DeadTimeSpec>;
#[doc = "pwm_mc0_dead_time (from bouffalo_sdk lhal)"]
pub mod pwm_mc0_dead_time;
#[doc = "pwm_mc0_ch0_thre (rw) register accessor: pwm_mc0_ch0_thre (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`pwm_mc0_ch0_thre::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwm_mc0_ch0_thre::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pwm_mc0_ch0_thre`] module"]
#[doc(alias = "pwm_mc0_ch0_thre")]
pub type PwmMc0Ch0Thre = crate::Reg<pwm_mc0_ch0_thre::PwmMc0Ch0ThreSpec>;
#[doc = "pwm_mc0_ch0_thre (from bouffalo_sdk lhal)"]
pub mod pwm_mc0_ch0_thre;
#[doc = "pwm_mc0_ch1_thre (rw) register accessor: pwm_mc0_ch1_thre (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`pwm_mc0_ch1_thre::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwm_mc0_ch1_thre::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pwm_mc0_ch1_thre`] module"]
#[doc(alias = "pwm_mc0_ch1_thre")]
pub type PwmMc0Ch1Thre = crate::Reg<pwm_mc0_ch1_thre::PwmMc0Ch1ThreSpec>;
#[doc = "pwm_mc0_ch1_thre (from bouffalo_sdk lhal)"]
pub mod pwm_mc0_ch1_thre;
#[doc = "pwm_mc0_ch2_thre (rw) register accessor: pwm_mc0_ch2_thre (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`pwm_mc0_ch2_thre::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwm_mc0_ch2_thre::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pwm_mc0_ch2_thre`] module"]
#[doc(alias = "pwm_mc0_ch2_thre")]
pub type PwmMc0Ch2Thre = crate::Reg<pwm_mc0_ch2_thre::PwmMc0Ch2ThreSpec>;
#[doc = "pwm_mc0_ch2_thre (from bouffalo_sdk lhal)"]
pub mod pwm_mc0_ch2_thre;
#[doc = "pwm_mc0_ch3_thre (rw) register accessor: pwm_mc0_ch3_thre (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`pwm_mc0_ch3_thre::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwm_mc0_ch3_thre::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pwm_mc0_ch3_thre`] module"]
#[doc(alias = "pwm_mc0_ch3_thre")]
pub type PwmMc0Ch3Thre = crate::Reg<pwm_mc0_ch3_thre::PwmMc0Ch3ThreSpec>;
#[doc = "pwm_mc0_ch3_thre (from bouffalo_sdk lhal)"]
pub mod pwm_mc0_ch3_thre;
#[doc = "pwm_mc0_int_sts (rw) register accessor: pwm_mc0_int_sts (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`pwm_mc0_int_sts::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwm_mc0_int_sts::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pwm_mc0_int_sts`] module"]
#[doc(alias = "pwm_mc0_int_sts")]
pub type PwmMc0IntSts = crate::Reg<pwm_mc0_int_sts::PwmMc0IntStsSpec>;
#[doc = "pwm_mc0_int_sts (from bouffalo_sdk lhal)"]
pub mod pwm_mc0_int_sts;
#[doc = "pwm_mc0_int_mask (rw) register accessor: pwm_mc0_int_mask (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`pwm_mc0_int_mask::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwm_mc0_int_mask::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pwm_mc0_int_mask`] module"]
#[doc(alias = "pwm_mc0_int_mask")]
pub type PwmMc0IntMask = crate::Reg<pwm_mc0_int_mask::PwmMc0IntMaskSpec>;
#[doc = "pwm_mc0_int_mask (from bouffalo_sdk lhal)"]
pub mod pwm_mc0_int_mask;
#[doc = "pwm_mc0_int_clear (rw) register accessor: pwm_mc0_int_clear (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`pwm_mc0_int_clear::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwm_mc0_int_clear::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pwm_mc0_int_clear`] module"]
#[doc(alias = "pwm_mc0_int_clear")]
pub type PwmMc0IntClear = crate::Reg<pwm_mc0_int_clear::PwmMc0IntClearSpec>;
#[doc = "pwm_mc0_int_clear (from bouffalo_sdk lhal)"]
pub mod pwm_mc0_int_clear;
#[doc = "pwm_mc0_int_en (rw) register accessor: pwm_mc0_int_en (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`pwm_mc0_int_en::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwm_mc0_int_en::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pwm_mc0_int_en`] module"]
#[doc(alias = "pwm_mc0_int_en")]
pub type PwmMc0IntEn = crate::Reg<pwm_mc0_int_en::PwmMc0IntEnSpec>;
#[doc = "pwm_mc0_int_en (from bouffalo_sdk lhal)"]
pub mod pwm_mc0_int_en;
