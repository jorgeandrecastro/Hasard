#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    ctl0: Ctl0,
    cs0: Cs0,
    ctl1: Ctl1,
    cs1: Cs1,
    par0: Par0,
    par1: Par1,
    par2: Par2,
    _reserved7: [u8; 0x04],
    rfctl: Rfctl,
    rfpar: Rfpar,
    _reserved9: [u8; 0x04],
    intf: Intf,
    inten: Inten,
    intc: Intc,
}
impl RegisterBlock {
    #[doc = "0x00 - < PMU control register 0"]
    #[inline(always)]
    pub const fn ctl0(&self) -> &Ctl0 {
        &self.ctl0
    }
    #[doc = "0x04 - < PMU control and status register 0"]
    #[inline(always)]
    pub const fn cs0(&self) -> &Cs0 {
        &self.cs0
    }
    #[doc = "0x08 - < PMU control register 1"]
    #[inline(always)]
    pub const fn ctl1(&self) -> &Ctl1 {
        &self.ctl1
    }
    #[doc = "0x0c - < PMU control and status register 1"]
    #[inline(always)]
    pub const fn cs1(&self) -> &Cs1 {
        &self.cs1
    }
    #[doc = "0x10 - < PMU parameter register 0"]
    #[inline(always)]
    pub const fn par0(&self) -> &Par0 {
        &self.par0
    }
    #[doc = "0x14 - < PMU parameter register 1"]
    #[inline(always)]
    pub const fn par1(&self) -> &Par1 {
        &self.par1
    }
    #[doc = "0x18 - < PMU parameter register 2"]
    #[inline(always)]
    pub const fn par2(&self) -> &Par2 {
        &self.par2
    }
    #[doc = "0x20 - < PMU RF control register"]
    #[inline(always)]
    pub const fn rfctl(&self) -> &Rfctl {
        &self.rfctl
    }
    #[doc = "0x24 - < PMU RF timer parameter register"]
    #[inline(always)]
    pub const fn rfpar(&self) -> &Rfpar {
        &self.rfpar
    }
    #[doc = "0x2c - < PMU BLE interrupt flag register"]
    #[inline(always)]
    pub const fn intf(&self) -> &Intf {
        &self.intf
    }
    #[doc = "0x30 - < PMU BLE interrupt enable register"]
    #[inline(always)]
    pub const fn inten(&self) -> &Inten {
        &self.inten
    }
    #[doc = "0x34 - < PMU BLE interrupt clear register"]
    #[inline(always)]
    pub const fn intc(&self) -> &Intc {
        &self.intc
    }
}
#[doc = "ctl0 (rw) register accessor: < PMU control register 0\n\nYou can [`read`](crate::Reg::read) this register and get [`ctl0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctl0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctl0`] module"]
#[doc(alias = "ctl0")]
pub type Ctl0 = crate::Reg<ctl0::Ctl0Spec>;
#[doc = "< PMU control register 0"]
pub mod ctl0;
#[doc = "cs0 (rw) register accessor: < PMU control and status register 0\n\nYou can [`read`](crate::Reg::read) this register and get [`cs0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cs0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cs0`] module"]
#[doc(alias = "cs0")]
pub type Cs0 = crate::Reg<cs0::Cs0Spec>;
#[doc = "< PMU control and status register 0"]
pub mod cs0;
#[doc = "ctl1 (rw) register accessor: < PMU control register 1\n\nYou can [`read`](crate::Reg::read) this register and get [`ctl1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctl1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctl1`] module"]
#[doc(alias = "ctl1")]
pub type Ctl1 = crate::Reg<ctl1::Ctl1Spec>;
#[doc = "< PMU control register 1"]
pub mod ctl1;
#[doc = "cs1 (rw) register accessor: < PMU control and status register 1\n\nYou can [`read`](crate::Reg::read) this register and get [`cs1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cs1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cs1`] module"]
#[doc(alias = "cs1")]
pub type Cs1 = crate::Reg<cs1::Cs1Spec>;
#[doc = "< PMU control and status register 1"]
pub mod cs1;
#[doc = "par0 (rw) register accessor: < PMU parameter register 0\n\nYou can [`read`](crate::Reg::read) this register and get [`par0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`par0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@par0`] module"]
#[doc(alias = "par0")]
pub type Par0 = crate::Reg<par0::Par0Spec>;
#[doc = "< PMU parameter register 0"]
pub mod par0;
#[doc = "par1 (rw) register accessor: < PMU parameter register 1\n\nYou can [`read`](crate::Reg::read) this register and get [`par1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`par1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@par1`] module"]
#[doc(alias = "par1")]
pub type Par1 = crate::Reg<par1::Par1Spec>;
#[doc = "< PMU parameter register 1"]
pub mod par1;
#[doc = "par2 (rw) register accessor: < PMU parameter register 2\n\nYou can [`read`](crate::Reg::read) this register and get [`par2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`par2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@par2`] module"]
#[doc(alias = "par2")]
pub type Par2 = crate::Reg<par2::Par2Spec>;
#[doc = "< PMU parameter register 2"]
pub mod par2;
#[doc = "rfctl (rw) register accessor: < PMU RF control register\n\nYou can [`read`](crate::Reg::read) this register and get [`rfctl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rfctl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rfctl`] module"]
#[doc(alias = "rfctl")]
pub type Rfctl = crate::Reg<rfctl::RfctlSpec>;
#[doc = "< PMU RF control register"]
pub mod rfctl;
#[doc = "rfpar (rw) register accessor: < PMU RF timer parameter register\n\nYou can [`read`](crate::Reg::read) this register and get [`rfpar::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rfpar::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rfpar`] module"]
#[doc(alias = "rfpar")]
pub type Rfpar = crate::Reg<rfpar::RfparSpec>;
#[doc = "< PMU RF timer parameter register"]
pub mod rfpar;
#[doc = "intf (rw) register accessor: < PMU BLE interrupt flag register\n\nYou can [`read`](crate::Reg::read) this register and get [`intf::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`intf::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@intf`] module"]
#[doc(alias = "intf")]
pub type Intf = crate::Reg<intf::IntfSpec>;
#[doc = "< PMU BLE interrupt flag register"]
pub mod intf;
#[doc = "inten (rw) register accessor: < PMU BLE interrupt enable register\n\nYou can [`read`](crate::Reg::read) this register and get [`inten::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`inten::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@inten`] module"]
#[doc(alias = "inten")]
pub type Inten = crate::Reg<inten::IntenSpec>;
#[doc = "< PMU BLE interrupt enable register"]
pub mod inten;
#[doc = "intc (rw) register accessor: < PMU BLE interrupt clear register\n\nYou can [`read`](crate::Reg::read) this register and get [`intc::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`intc::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@intc`] module"]
#[doc(alias = "intc")]
pub type Intc = crate::Reg<intc::IntcSpec>;
#[doc = "< PMU BLE interrupt clear register"]
pub mod intc;
