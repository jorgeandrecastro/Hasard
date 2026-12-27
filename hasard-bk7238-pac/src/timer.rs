#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    timer0_cnt: Timer0Cnt,
    timer1_cnt: Timer1Cnt,
    timer2_cnt: Timer2Cnt,
    timer0_2_ctl: Timer0_2Ctl,
    timer0_2_read_ctl: Timer0_2ReadCtl,
    _reserved5: [u8; 0x2c],
    timer3_cnt: Timer3Cnt,
    timer4_cnt: Timer4Cnt,
    timer5_cnt: Timer5Cnt,
    timer3_5_ctl: Timer3_5Ctl,
    timer3_5_read_ctl: Timer3_5ReadCtl,
}
impl RegisterBlock {
    #[doc = "0x00 - timer0_cnt register"]
    #[inline(always)]
    pub const fn timer0_cnt(&self) -> &Timer0Cnt {
        &self.timer0_cnt
    }
    #[doc = "0x04 - timer1_cnt register"]
    #[inline(always)]
    pub const fn timer1_cnt(&self) -> &Timer1Cnt {
        &self.timer1_cnt
    }
    #[doc = "0x08 - timer2_cnt register"]
    #[inline(always)]
    pub const fn timer2_cnt(&self) -> &Timer2Cnt {
        &self.timer2_cnt
    }
    #[doc = "0x0c - timer0_2_ctl register"]
    #[inline(always)]
    pub const fn timer0_2_ctl(&self) -> &Timer0_2Ctl {
        &self.timer0_2_ctl
    }
    #[doc = "0x10 - timer0_2_read_ctl register"]
    #[inline(always)]
    pub const fn timer0_2_read_ctl(&self) -> &Timer0_2ReadCtl {
        &self.timer0_2_read_ctl
    }
    #[doc = "0x40 - timer3_cnt register"]
    #[inline(always)]
    pub const fn timer3_cnt(&self) -> &Timer3Cnt {
        &self.timer3_cnt
    }
    #[doc = "0x44 - timer4_cnt register"]
    #[inline(always)]
    pub const fn timer4_cnt(&self) -> &Timer4Cnt {
        &self.timer4_cnt
    }
    #[doc = "0x48 - timer5_cnt register"]
    #[inline(always)]
    pub const fn timer5_cnt(&self) -> &Timer5Cnt {
        &self.timer5_cnt
    }
    #[doc = "0x4c - timer3_5_ctl register"]
    #[inline(always)]
    pub const fn timer3_5_ctl(&self) -> &Timer3_5Ctl {
        &self.timer3_5_ctl
    }
    #[doc = "0x50 - timer3_5_read_ctl register"]
    #[inline(always)]
    pub const fn timer3_5_read_ctl(&self) -> &Timer3_5ReadCtl {
        &self.timer3_5_read_ctl
    }
}
#[doc = "timer0_cnt (rw) register accessor: timer0_cnt register\n\nYou can [`read`](crate::Reg::read) this register and get [`timer0_cnt::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer0_cnt::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timer0_cnt`] module"]
#[doc(alias = "timer0_cnt")]
pub type Timer0Cnt = crate::Reg<timer0_cnt::Timer0CntSpec>;
#[doc = "timer0_cnt register"]
pub mod timer0_cnt;
#[doc = "timer1_cnt (rw) register accessor: timer1_cnt register\n\nYou can [`read`](crate::Reg::read) this register and get [`timer1_cnt::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer1_cnt::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timer1_cnt`] module"]
#[doc(alias = "timer1_cnt")]
pub type Timer1Cnt = crate::Reg<timer1_cnt::Timer1CntSpec>;
#[doc = "timer1_cnt register"]
pub mod timer1_cnt;
#[doc = "timer2_cnt (rw) register accessor: timer2_cnt register\n\nYou can [`read`](crate::Reg::read) this register and get [`timer2_cnt::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer2_cnt::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timer2_cnt`] module"]
#[doc(alias = "timer2_cnt")]
pub type Timer2Cnt = crate::Reg<timer2_cnt::Timer2CntSpec>;
#[doc = "timer2_cnt register"]
pub mod timer2_cnt;
#[doc = "timer0_2_ctl (rw) register accessor: timer0_2_ctl register\n\nYou can [`read`](crate::Reg::read) this register and get [`timer0_2_ctl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer0_2_ctl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timer0_2_ctl`] module"]
#[doc(alias = "timer0_2_ctl")]
pub type Timer0_2Ctl = crate::Reg<timer0_2_ctl::Timer0_2CtlSpec>;
#[doc = "timer0_2_ctl register"]
pub mod timer0_2_ctl;
#[doc = "timer0_2_read_ctl (rw) register accessor: timer0_2_read_ctl register\n\nYou can [`read`](crate::Reg::read) this register and get [`timer0_2_read_ctl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer0_2_read_ctl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timer0_2_read_ctl`] module"]
#[doc(alias = "timer0_2_read_ctl")]
pub type Timer0_2ReadCtl = crate::Reg<timer0_2_read_ctl::Timer0_2ReadCtlSpec>;
#[doc = "timer0_2_read_ctl register"]
pub mod timer0_2_read_ctl;
#[doc = "timer3_cnt (rw) register accessor: timer3_cnt register\n\nYou can [`read`](crate::Reg::read) this register and get [`timer3_cnt::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer3_cnt::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timer3_cnt`] module"]
#[doc(alias = "timer3_cnt")]
pub type Timer3Cnt = crate::Reg<timer3_cnt::Timer3CntSpec>;
#[doc = "timer3_cnt register"]
pub mod timer3_cnt;
#[doc = "timer4_cnt (rw) register accessor: timer4_cnt register\n\nYou can [`read`](crate::Reg::read) this register and get [`timer4_cnt::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer4_cnt::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timer4_cnt`] module"]
#[doc(alias = "timer4_cnt")]
pub type Timer4Cnt = crate::Reg<timer4_cnt::Timer4CntSpec>;
#[doc = "timer4_cnt register"]
pub mod timer4_cnt;
#[doc = "timer5_cnt (rw) register accessor: timer5_cnt register\n\nYou can [`read`](crate::Reg::read) this register and get [`timer5_cnt::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer5_cnt::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timer5_cnt`] module"]
#[doc(alias = "timer5_cnt")]
pub type Timer5Cnt = crate::Reg<timer5_cnt::Timer5CntSpec>;
#[doc = "timer5_cnt register"]
pub mod timer5_cnt;
#[doc = "timer3_5_ctl (rw) register accessor: timer3_5_ctl register\n\nYou can [`read`](crate::Reg::read) this register and get [`timer3_5_ctl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer3_5_ctl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timer3_5_ctl`] module"]
#[doc(alias = "timer3_5_ctl")]
pub type Timer3_5Ctl = crate::Reg<timer3_5_ctl::Timer3_5CtlSpec>;
#[doc = "timer3_5_ctl register"]
pub mod timer3_5_ctl;
#[doc = "timer3_5_read_ctl (rw) register accessor: timer3_5_read_ctl register\n\nYou can [`read`](crate::Reg::read) this register and get [`timer3_5_read_ctl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer3_5_read_ctl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timer3_5_read_ctl`] module"]
#[doc(alias = "timer3_5_read_ctl")]
pub type Timer3_5ReadCtl = crate::Reg<timer3_5_read_ctl::Timer3_5ReadCtlSpec>;
#[doc = "timer3_5_read_ctl register"]
pub mod timer3_5_read_ctl;
