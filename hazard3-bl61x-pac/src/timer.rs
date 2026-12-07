#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    timer_tccr: TimerTccr,
    _reserved1: [u8; 0x0c],
    timer_tmr0_0: TimerTmr0_0,
    timer_tmr0_1: TimerTmr0_1,
    timer_tmr0_2: TimerTmr0_2,
    timer_tmr1_0: TimerTmr1_0,
    timer_tmr1_1: TimerTmr1_1,
    timer_tmr1_2: TimerTmr1_2,
    _reserved7: [u8; 0x04],
    timer_tcr0: TimerTcr0,
    timer_tcr1: TimerTcr1,
    _reserved9: [u8; 0x04],
    timer_tsr0: TimerTsr0,
    timer_tsr1: TimerTsr1,
    _reserved11: [u8; 0x04],
    timer_tier0: TimerTier0,
    timer_tier1: TimerTier1,
    _reserved13: [u8; 0x04],
    timer_tplvr0: TimerTplvr0,
    timer_tplvr1: TimerTplvr1,
    _reserved15: [u8; 0x04],
    timer_tplcr0: TimerTplcr0,
    timer_tplcr1: TimerTplcr1,
    timer_wmer: TimerWmer,
    timer_wmr: TimerWmr,
    timer_wvr: TimerWvr,
    timer_wsr: TimerWsr,
    _reserved21: [u8; 0x04],
    timer_ticr0: TimerTicr0,
    timer_ticr1: TimerTicr1,
    timer_wicr: TimerWicr,
    timer_tcer: TimerTcer,
    timer_tcmr: TimerTcmr,
    _reserved26: [u8; 0x04],
    timer_tilr0: TimerTilr0,
    timer_tilr1: TimerTilr1,
    timer_wcr: TimerWcr,
    timer_wfar: TimerWfar,
    timer_wsar: TimerWsar,
    _reserved31: [u8; 0x04],
    timer_tcvwr0: TimerTcvwr0,
    timer_tcvwr1: TimerTcvwr1,
    _reserved33: [u8; 0x04],
    timer_tcvsyn0: TimerTcvsyn0,
    timer_tcvsyn1: TimerTcvsyn1,
    timer_tcdr: TimerTcdr,
    timer_gpio: TimerGpio,
    timer_gpio_lat1: TimerGpioLat1,
    timer_gpio_lat2: TimerGpioLat2,
    timer_tcdr_force: TimerTcdrForce,
}
impl RegisterBlock {
    #[doc = "0x00 - timer_tccr (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn timer_tccr(&self) -> &TimerTccr {
        &self.timer_tccr
    }
    #[doc = "0x10 - timer_tmr0_0 (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn timer_tmr0_0(&self) -> &TimerTmr0_0 {
        &self.timer_tmr0_0
    }
    #[doc = "0x14 - timer_tmr0_1 (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn timer_tmr0_1(&self) -> &TimerTmr0_1 {
        &self.timer_tmr0_1
    }
    #[doc = "0x18 - timer_tmr0_2 (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn timer_tmr0_2(&self) -> &TimerTmr0_2 {
        &self.timer_tmr0_2
    }
    #[doc = "0x1c - timer_tmr1_0 (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn timer_tmr1_0(&self) -> &TimerTmr1_0 {
        &self.timer_tmr1_0
    }
    #[doc = "0x20 - timer_tmr1_1 (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn timer_tmr1_1(&self) -> &TimerTmr1_1 {
        &self.timer_tmr1_1
    }
    #[doc = "0x24 - timer_tmr1_2 (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn timer_tmr1_2(&self) -> &TimerTmr1_2 {
        &self.timer_tmr1_2
    }
    #[doc = "0x2c - timer_tcr0 (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn timer_tcr0(&self) -> &TimerTcr0 {
        &self.timer_tcr0
    }
    #[doc = "0x30 - timer_tcr1 (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn timer_tcr1(&self) -> &TimerTcr1 {
        &self.timer_tcr1
    }
    #[doc = "0x38 - timer_tsr0 (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn timer_tsr0(&self) -> &TimerTsr0 {
        &self.timer_tsr0
    }
    #[doc = "0x3c - timer_tsr1 (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn timer_tsr1(&self) -> &TimerTsr1 {
        &self.timer_tsr1
    }
    #[doc = "0x44 - timer_tier0 (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn timer_tier0(&self) -> &TimerTier0 {
        &self.timer_tier0
    }
    #[doc = "0x48 - timer_tier1 (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn timer_tier1(&self) -> &TimerTier1 {
        &self.timer_tier1
    }
    #[doc = "0x50 - timer_tplvr0 (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn timer_tplvr0(&self) -> &TimerTplvr0 {
        &self.timer_tplvr0
    }
    #[doc = "0x54 - timer_tplvr1 (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn timer_tplvr1(&self) -> &TimerTplvr1 {
        &self.timer_tplvr1
    }
    #[doc = "0x5c - timer_tplcr0 (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn timer_tplcr0(&self) -> &TimerTplcr0 {
        &self.timer_tplcr0
    }
    #[doc = "0x60 - timer_tplcr1 (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn timer_tplcr1(&self) -> &TimerTplcr1 {
        &self.timer_tplcr1
    }
    #[doc = "0x64 - timer_wmer (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn timer_wmer(&self) -> &TimerWmer {
        &self.timer_wmer
    }
    #[doc = "0x68 - timer_wmr (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn timer_wmr(&self) -> &TimerWmr {
        &self.timer_wmr
    }
    #[doc = "0x6c - timer_wvr (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn timer_wvr(&self) -> &TimerWvr {
        &self.timer_wvr
    }
    #[doc = "0x70 - timer_wsr (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn timer_wsr(&self) -> &TimerWsr {
        &self.timer_wsr
    }
    #[doc = "0x78 - timer_ticr0 (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn timer_ticr0(&self) -> &TimerTicr0 {
        &self.timer_ticr0
    }
    #[doc = "0x7c - timer_ticr1 (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn timer_ticr1(&self) -> &TimerTicr1 {
        &self.timer_ticr1
    }
    #[doc = "0x80 - timer_wicr (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn timer_wicr(&self) -> &TimerWicr {
        &self.timer_wicr
    }
    #[doc = "0x84 - timer_tcer (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn timer_tcer(&self) -> &TimerTcer {
        &self.timer_tcer
    }
    #[doc = "0x88 - timer_tcmr (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn timer_tcmr(&self) -> &TimerTcmr {
        &self.timer_tcmr
    }
    #[doc = "0x90 - timer_tilr0 (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn timer_tilr0(&self) -> &TimerTilr0 {
        &self.timer_tilr0
    }
    #[doc = "0x94 - timer_tilr1 (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn timer_tilr1(&self) -> &TimerTilr1 {
        &self.timer_tilr1
    }
    #[doc = "0x98 - timer_wcr (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn timer_wcr(&self) -> &TimerWcr {
        &self.timer_wcr
    }
    #[doc = "0x9c - timer_wfar (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn timer_wfar(&self) -> &TimerWfar {
        &self.timer_wfar
    }
    #[doc = "0xa0 - timer_wsar (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn timer_wsar(&self) -> &TimerWsar {
        &self.timer_wsar
    }
    #[doc = "0xa8 - timer_tcvwr0 (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn timer_tcvwr0(&self) -> &TimerTcvwr0 {
        &self.timer_tcvwr0
    }
    #[doc = "0xac - timer_tcvwr1 (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn timer_tcvwr1(&self) -> &TimerTcvwr1 {
        &self.timer_tcvwr1
    }
    #[doc = "0xb4 - timer_tcvsyn0 (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn timer_tcvsyn0(&self) -> &TimerTcvsyn0 {
        &self.timer_tcvsyn0
    }
    #[doc = "0xb8 - timer_tcvsyn1 (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn timer_tcvsyn1(&self) -> &TimerTcvsyn1 {
        &self.timer_tcvsyn1
    }
    #[doc = "0xbc - timer_tcdr (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn timer_tcdr(&self) -> &TimerTcdr {
        &self.timer_tcdr
    }
    #[doc = "0xc0 - timer_gpio (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn timer_gpio(&self) -> &TimerGpio {
        &self.timer_gpio
    }
    #[doc = "0xc4 - timer_gpio_lat1 (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn timer_gpio_lat1(&self) -> &TimerGpioLat1 {
        &self.timer_gpio_lat1
    }
    #[doc = "0xc8 - timer_gpio_lat2 (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn timer_gpio_lat2(&self) -> &TimerGpioLat2 {
        &self.timer_gpio_lat2
    }
    #[doc = "0xcc - timer_tcdr_force (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn timer_tcdr_force(&self) -> &TimerTcdrForce {
        &self.timer_tcdr_force
    }
}
#[doc = "timer_tccr (rw) register accessor: timer_tccr (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`timer_tccr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer_tccr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timer_tccr`] module"]
#[doc(alias = "timer_tccr")]
pub type TimerTccr = crate::Reg<timer_tccr::TimerTccrSpec>;
#[doc = "timer_tccr (from bouffalo_sdk lhal)"]
pub mod timer_tccr;
#[doc = "timer_tmr0_0 (rw) register accessor: timer_tmr0_0 (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`timer_tmr0_0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer_tmr0_0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timer_tmr0_0`] module"]
#[doc(alias = "timer_tmr0_0")]
pub type TimerTmr0_0 = crate::Reg<timer_tmr0_0::TimerTmr0_0Spec>;
#[doc = "timer_tmr0_0 (from bouffalo_sdk lhal)"]
pub mod timer_tmr0_0;
#[doc = "timer_tmr0_1 (rw) register accessor: timer_tmr0_1 (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`timer_tmr0_1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer_tmr0_1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timer_tmr0_1`] module"]
#[doc(alias = "timer_tmr0_1")]
pub type TimerTmr0_1 = crate::Reg<timer_tmr0_1::TimerTmr0_1Spec>;
#[doc = "timer_tmr0_1 (from bouffalo_sdk lhal)"]
pub mod timer_tmr0_1;
#[doc = "timer_tmr0_2 (rw) register accessor: timer_tmr0_2 (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`timer_tmr0_2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer_tmr0_2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timer_tmr0_2`] module"]
#[doc(alias = "timer_tmr0_2")]
pub type TimerTmr0_2 = crate::Reg<timer_tmr0_2::TimerTmr0_2Spec>;
#[doc = "timer_tmr0_2 (from bouffalo_sdk lhal)"]
pub mod timer_tmr0_2;
#[doc = "timer_tmr1_0 (rw) register accessor: timer_tmr1_0 (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`timer_tmr1_0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer_tmr1_0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timer_tmr1_0`] module"]
#[doc(alias = "timer_tmr1_0")]
pub type TimerTmr1_0 = crate::Reg<timer_tmr1_0::TimerTmr1_0Spec>;
#[doc = "timer_tmr1_0 (from bouffalo_sdk lhal)"]
pub mod timer_tmr1_0;
#[doc = "timer_tmr1_1 (rw) register accessor: timer_tmr1_1 (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`timer_tmr1_1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer_tmr1_1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timer_tmr1_1`] module"]
#[doc(alias = "timer_tmr1_1")]
pub type TimerTmr1_1 = crate::Reg<timer_tmr1_1::TimerTmr1_1Spec>;
#[doc = "timer_tmr1_1 (from bouffalo_sdk lhal)"]
pub mod timer_tmr1_1;
#[doc = "timer_tmr1_2 (rw) register accessor: timer_tmr1_2 (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`timer_tmr1_2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer_tmr1_2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timer_tmr1_2`] module"]
#[doc(alias = "timer_tmr1_2")]
pub type TimerTmr1_2 = crate::Reg<timer_tmr1_2::TimerTmr1_2Spec>;
#[doc = "timer_tmr1_2 (from bouffalo_sdk lhal)"]
pub mod timer_tmr1_2;
#[doc = "timer_tcr0 (rw) register accessor: timer_tcr0 (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`timer_tcr0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer_tcr0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timer_tcr0`] module"]
#[doc(alias = "timer_tcr0")]
pub type TimerTcr0 = crate::Reg<timer_tcr0::TimerTcr0Spec>;
#[doc = "timer_tcr0 (from bouffalo_sdk lhal)"]
pub mod timer_tcr0;
#[doc = "timer_tcr1 (rw) register accessor: timer_tcr1 (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`timer_tcr1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer_tcr1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timer_tcr1`] module"]
#[doc(alias = "timer_tcr1")]
pub type TimerTcr1 = crate::Reg<timer_tcr1::TimerTcr1Spec>;
#[doc = "timer_tcr1 (from bouffalo_sdk lhal)"]
pub mod timer_tcr1;
#[doc = "timer_tsr0 (rw) register accessor: timer_tsr0 (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`timer_tsr0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer_tsr0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timer_tsr0`] module"]
#[doc(alias = "timer_tsr0")]
pub type TimerTsr0 = crate::Reg<timer_tsr0::TimerTsr0Spec>;
#[doc = "timer_tsr0 (from bouffalo_sdk lhal)"]
pub mod timer_tsr0;
#[doc = "timer_tsr1 (rw) register accessor: timer_tsr1 (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`timer_tsr1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer_tsr1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timer_tsr1`] module"]
#[doc(alias = "timer_tsr1")]
pub type TimerTsr1 = crate::Reg<timer_tsr1::TimerTsr1Spec>;
#[doc = "timer_tsr1 (from bouffalo_sdk lhal)"]
pub mod timer_tsr1;
#[doc = "timer_tier0 (rw) register accessor: timer_tier0 (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`timer_tier0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer_tier0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timer_tier0`] module"]
#[doc(alias = "timer_tier0")]
pub type TimerTier0 = crate::Reg<timer_tier0::TimerTier0Spec>;
#[doc = "timer_tier0 (from bouffalo_sdk lhal)"]
pub mod timer_tier0;
#[doc = "timer_tier1 (rw) register accessor: timer_tier1 (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`timer_tier1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer_tier1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timer_tier1`] module"]
#[doc(alias = "timer_tier1")]
pub type TimerTier1 = crate::Reg<timer_tier1::TimerTier1Spec>;
#[doc = "timer_tier1 (from bouffalo_sdk lhal)"]
pub mod timer_tier1;
#[doc = "timer_tplvr0 (rw) register accessor: timer_tplvr0 (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`timer_tplvr0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer_tplvr0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timer_tplvr0`] module"]
#[doc(alias = "timer_tplvr0")]
pub type TimerTplvr0 = crate::Reg<timer_tplvr0::TimerTplvr0Spec>;
#[doc = "timer_tplvr0 (from bouffalo_sdk lhal)"]
pub mod timer_tplvr0;
#[doc = "timer_tplvr1 (rw) register accessor: timer_tplvr1 (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`timer_tplvr1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer_tplvr1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timer_tplvr1`] module"]
#[doc(alias = "timer_tplvr1")]
pub type TimerTplvr1 = crate::Reg<timer_tplvr1::TimerTplvr1Spec>;
#[doc = "timer_tplvr1 (from bouffalo_sdk lhal)"]
pub mod timer_tplvr1;
#[doc = "timer_tplcr0 (rw) register accessor: timer_tplcr0 (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`timer_tplcr0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer_tplcr0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timer_tplcr0`] module"]
#[doc(alias = "timer_tplcr0")]
pub type TimerTplcr0 = crate::Reg<timer_tplcr0::TimerTplcr0Spec>;
#[doc = "timer_tplcr0 (from bouffalo_sdk lhal)"]
pub mod timer_tplcr0;
#[doc = "timer_tplcr1 (rw) register accessor: timer_tplcr1 (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`timer_tplcr1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer_tplcr1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timer_tplcr1`] module"]
#[doc(alias = "timer_tplcr1")]
pub type TimerTplcr1 = crate::Reg<timer_tplcr1::TimerTplcr1Spec>;
#[doc = "timer_tplcr1 (from bouffalo_sdk lhal)"]
pub mod timer_tplcr1;
#[doc = "timer_wmer (rw) register accessor: timer_wmer (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`timer_wmer::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer_wmer::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timer_wmer`] module"]
#[doc(alias = "timer_wmer")]
pub type TimerWmer = crate::Reg<timer_wmer::TimerWmerSpec>;
#[doc = "timer_wmer (from bouffalo_sdk lhal)"]
pub mod timer_wmer;
#[doc = "timer_wmr (rw) register accessor: timer_wmr (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`timer_wmr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer_wmr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timer_wmr`] module"]
#[doc(alias = "timer_wmr")]
pub type TimerWmr = crate::Reg<timer_wmr::TimerWmrSpec>;
#[doc = "timer_wmr (from bouffalo_sdk lhal)"]
pub mod timer_wmr;
#[doc = "timer_wvr (rw) register accessor: timer_wvr (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`timer_wvr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer_wvr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timer_wvr`] module"]
#[doc(alias = "timer_wvr")]
pub type TimerWvr = crate::Reg<timer_wvr::TimerWvrSpec>;
#[doc = "timer_wvr (from bouffalo_sdk lhal)"]
pub mod timer_wvr;
#[doc = "timer_wsr (rw) register accessor: timer_wsr (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`timer_wsr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer_wsr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timer_wsr`] module"]
#[doc(alias = "timer_wsr")]
pub type TimerWsr = crate::Reg<timer_wsr::TimerWsrSpec>;
#[doc = "timer_wsr (from bouffalo_sdk lhal)"]
pub mod timer_wsr;
#[doc = "timer_ticr0 (rw) register accessor: timer_ticr0 (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`timer_ticr0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer_ticr0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timer_ticr0`] module"]
#[doc(alias = "timer_ticr0")]
pub type TimerTicr0 = crate::Reg<timer_ticr0::TimerTicr0Spec>;
#[doc = "timer_ticr0 (from bouffalo_sdk lhal)"]
pub mod timer_ticr0;
#[doc = "timer_ticr1 (rw) register accessor: timer_ticr1 (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`timer_ticr1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer_ticr1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timer_ticr1`] module"]
#[doc(alias = "timer_ticr1")]
pub type TimerTicr1 = crate::Reg<timer_ticr1::TimerTicr1Spec>;
#[doc = "timer_ticr1 (from bouffalo_sdk lhal)"]
pub mod timer_ticr1;
#[doc = "timer_wicr (rw) register accessor: timer_wicr (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`timer_wicr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer_wicr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timer_wicr`] module"]
#[doc(alias = "timer_wicr")]
pub type TimerWicr = crate::Reg<timer_wicr::TimerWicrSpec>;
#[doc = "timer_wicr (from bouffalo_sdk lhal)"]
pub mod timer_wicr;
#[doc = "timer_tcer (rw) register accessor: timer_tcer (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`timer_tcer::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer_tcer::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timer_tcer`] module"]
#[doc(alias = "timer_tcer")]
pub type TimerTcer = crate::Reg<timer_tcer::TimerTcerSpec>;
#[doc = "timer_tcer (from bouffalo_sdk lhal)"]
pub mod timer_tcer;
#[doc = "timer_tcmr (rw) register accessor: timer_tcmr (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`timer_tcmr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer_tcmr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timer_tcmr`] module"]
#[doc(alias = "timer_tcmr")]
pub type TimerTcmr = crate::Reg<timer_tcmr::TimerTcmrSpec>;
#[doc = "timer_tcmr (from bouffalo_sdk lhal)"]
pub mod timer_tcmr;
#[doc = "timer_tilr0 (rw) register accessor: timer_tilr0 (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`timer_tilr0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer_tilr0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timer_tilr0`] module"]
#[doc(alias = "timer_tilr0")]
pub type TimerTilr0 = crate::Reg<timer_tilr0::TimerTilr0Spec>;
#[doc = "timer_tilr0 (from bouffalo_sdk lhal)"]
pub mod timer_tilr0;
#[doc = "timer_tilr1 (rw) register accessor: timer_tilr1 (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`timer_tilr1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer_tilr1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timer_tilr1`] module"]
#[doc(alias = "timer_tilr1")]
pub type TimerTilr1 = crate::Reg<timer_tilr1::TimerTilr1Spec>;
#[doc = "timer_tilr1 (from bouffalo_sdk lhal)"]
pub mod timer_tilr1;
#[doc = "timer_wcr (rw) register accessor: timer_wcr (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`timer_wcr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer_wcr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timer_wcr`] module"]
#[doc(alias = "timer_wcr")]
pub type TimerWcr = crate::Reg<timer_wcr::TimerWcrSpec>;
#[doc = "timer_wcr (from bouffalo_sdk lhal)"]
pub mod timer_wcr;
#[doc = "timer_wfar (rw) register accessor: timer_wfar (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`timer_wfar::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer_wfar::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timer_wfar`] module"]
#[doc(alias = "timer_wfar")]
pub type TimerWfar = crate::Reg<timer_wfar::TimerWfarSpec>;
#[doc = "timer_wfar (from bouffalo_sdk lhal)"]
pub mod timer_wfar;
#[doc = "timer_wsar (rw) register accessor: timer_wsar (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`timer_wsar::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer_wsar::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timer_wsar`] module"]
#[doc(alias = "timer_wsar")]
pub type TimerWsar = crate::Reg<timer_wsar::TimerWsarSpec>;
#[doc = "timer_wsar (from bouffalo_sdk lhal)"]
pub mod timer_wsar;
#[doc = "timer_tcvwr0 (rw) register accessor: timer_tcvwr0 (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`timer_tcvwr0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer_tcvwr0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timer_tcvwr0`] module"]
#[doc(alias = "timer_tcvwr0")]
pub type TimerTcvwr0 = crate::Reg<timer_tcvwr0::TimerTcvwr0Spec>;
#[doc = "timer_tcvwr0 (from bouffalo_sdk lhal)"]
pub mod timer_tcvwr0;
#[doc = "timer_tcvwr1 (rw) register accessor: timer_tcvwr1 (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`timer_tcvwr1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer_tcvwr1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timer_tcvwr1`] module"]
#[doc(alias = "timer_tcvwr1")]
pub type TimerTcvwr1 = crate::Reg<timer_tcvwr1::TimerTcvwr1Spec>;
#[doc = "timer_tcvwr1 (from bouffalo_sdk lhal)"]
pub mod timer_tcvwr1;
#[doc = "timer_tcvsyn0 (rw) register accessor: timer_tcvsyn0 (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`timer_tcvsyn0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer_tcvsyn0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timer_tcvsyn0`] module"]
#[doc(alias = "timer_tcvsyn0")]
pub type TimerTcvsyn0 = crate::Reg<timer_tcvsyn0::TimerTcvsyn0Spec>;
#[doc = "timer_tcvsyn0 (from bouffalo_sdk lhal)"]
pub mod timer_tcvsyn0;
#[doc = "timer_tcvsyn1 (rw) register accessor: timer_tcvsyn1 (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`timer_tcvsyn1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer_tcvsyn1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timer_tcvsyn1`] module"]
#[doc(alias = "timer_tcvsyn1")]
pub type TimerTcvsyn1 = crate::Reg<timer_tcvsyn1::TimerTcvsyn1Spec>;
#[doc = "timer_tcvsyn1 (from bouffalo_sdk lhal)"]
pub mod timer_tcvsyn1;
#[doc = "timer_tcdr (rw) register accessor: timer_tcdr (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`timer_tcdr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer_tcdr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timer_tcdr`] module"]
#[doc(alias = "timer_tcdr")]
pub type TimerTcdr = crate::Reg<timer_tcdr::TimerTcdrSpec>;
#[doc = "timer_tcdr (from bouffalo_sdk lhal)"]
pub mod timer_tcdr;
#[doc = "timer_gpio (rw) register accessor: timer_gpio (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`timer_gpio::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer_gpio::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timer_gpio`] module"]
#[doc(alias = "timer_gpio")]
pub type TimerGpio = crate::Reg<timer_gpio::TimerGpioSpec>;
#[doc = "timer_gpio (from bouffalo_sdk lhal)"]
pub mod timer_gpio;
#[doc = "timer_gpio_lat1 (rw) register accessor: timer_gpio_lat1 (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`timer_gpio_lat1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer_gpio_lat1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timer_gpio_lat1`] module"]
#[doc(alias = "timer_gpio_lat1")]
pub type TimerGpioLat1 = crate::Reg<timer_gpio_lat1::TimerGpioLat1Spec>;
#[doc = "timer_gpio_lat1 (from bouffalo_sdk lhal)"]
pub mod timer_gpio_lat1;
#[doc = "timer_gpio_lat2 (rw) register accessor: timer_gpio_lat2 (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`timer_gpio_lat2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer_gpio_lat2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timer_gpio_lat2`] module"]
#[doc(alias = "timer_gpio_lat2")]
pub type TimerGpioLat2 = crate::Reg<timer_gpio_lat2::TimerGpioLat2Spec>;
#[doc = "timer_gpio_lat2 (from bouffalo_sdk lhal)"]
pub mod timer_gpio_lat2;
#[doc = "timer_tcdr_force (rw) register accessor: timer_tcdr_force (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`timer_tcdr_force::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer_tcdr_force::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timer_tcdr_force`] module"]
#[doc(alias = "timer_tcdr_force")]
pub type TimerTcdrForce = crate::Reg<timer_tcdr_force::TimerTcdrForceSpec>;
#[doc = "timer_tcdr_force (from bouffalo_sdk lhal)"]
pub mod timer_tcdr_force;
