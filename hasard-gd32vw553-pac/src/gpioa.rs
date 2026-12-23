#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    ctl: Ctl,
    omode: Omode,
    ospd: Ospd,
    pud: Pud,
    istat: Istat,
    octl: Octl,
    bop: Bop,
    lock: Lock,
    afsel0: Afsel0,
    afsel1: Afsel1,
    bc: Bc,
    tg: Tg,
}
impl RegisterBlock {
    #[doc = "0x00 - < GPIO port control register"]
    #[inline(always)]
    pub const fn ctl(&self) -> &Ctl {
        &self.ctl
    }
    #[doc = "0x04 - < GPIO port output mode register"]
    #[inline(always)]
    pub const fn omode(&self) -> &Omode {
        &self.omode
    }
    #[doc = "0x08 - < GPIO port output speed register"]
    #[inline(always)]
    pub const fn ospd(&self) -> &Ospd {
        &self.ospd
    }
    #[doc = "0x0c - < GPIO port pull-up/pull-down register"]
    #[inline(always)]
    pub const fn pud(&self) -> &Pud {
        &self.pud
    }
    #[doc = "0x10 - < GPIO port input status register"]
    #[inline(always)]
    pub const fn istat(&self) -> &Istat {
        &self.istat
    }
    #[doc = "0x14 - < GPIO port output control register"]
    #[inline(always)]
    pub const fn octl(&self) -> &Octl {
        &self.octl
    }
    #[doc = "0x18 - < GPIO port bit operation register"]
    #[inline(always)]
    pub const fn bop(&self) -> &Bop {
        &self.bop
    }
    #[doc = "0x1c - < GPIO port configuration lock register"]
    #[inline(always)]
    pub const fn lock(&self) -> &Lock {
        &self.lock
    }
    #[doc = "0x20 - < GPIO alternate function selected register 0"]
    #[inline(always)]
    pub const fn afsel0(&self) -> &Afsel0 {
        &self.afsel0
    }
    #[doc = "0x24 - < GPIO alternate function selected register 1"]
    #[inline(always)]
    pub const fn afsel1(&self) -> &Afsel1 {
        &self.afsel1
    }
    #[doc = "0x28 - < GPIO bit clear register"]
    #[inline(always)]
    pub const fn bc(&self) -> &Bc {
        &self.bc
    }
    #[doc = "0x2c - < GPIO port bit toggle register"]
    #[inline(always)]
    pub const fn tg(&self) -> &Tg {
        &self.tg
    }
}
#[doc = "ctl (rw) register accessor: < GPIO port control register\n\nYou can [`read`](crate::Reg::read) this register and get [`ctl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctl`] module"]
#[doc(alias = "ctl")]
pub type Ctl = crate::Reg<ctl::CtlSpec>;
#[doc = "< GPIO port control register"]
pub mod ctl;
#[doc = "omode (rw) register accessor: < GPIO port output mode register\n\nYou can [`read`](crate::Reg::read) this register and get [`omode::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`omode::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@omode`] module"]
#[doc(alias = "omode")]
pub type Omode = crate::Reg<omode::OmodeSpec>;
#[doc = "< GPIO port output mode register"]
pub mod omode;
#[doc = "ospd (rw) register accessor: < GPIO port output speed register\n\nYou can [`read`](crate::Reg::read) this register and get [`ospd::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ospd::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ospd`] module"]
#[doc(alias = "ospd")]
pub type Ospd = crate::Reg<ospd::OspdSpec>;
#[doc = "< GPIO port output speed register"]
pub mod ospd;
#[doc = "pud (rw) register accessor: < GPIO port pull-up/pull-down register\n\nYou can [`read`](crate::Reg::read) this register and get [`pud::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pud::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pud`] module"]
#[doc(alias = "pud")]
pub type Pud = crate::Reg<pud::PudSpec>;
#[doc = "< GPIO port pull-up/pull-down register"]
pub mod pud;
#[doc = "istat (rw) register accessor: < GPIO port input status register\n\nYou can [`read`](crate::Reg::read) this register and get [`istat::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`istat::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@istat`] module"]
#[doc(alias = "istat")]
pub type Istat = crate::Reg<istat::IstatSpec>;
#[doc = "< GPIO port input status register"]
pub mod istat;
#[doc = "octl (rw) register accessor: < GPIO port output control register\n\nYou can [`read`](crate::Reg::read) this register and get [`octl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`octl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@octl`] module"]
#[doc(alias = "octl")]
pub type Octl = crate::Reg<octl::OctlSpec>;
#[doc = "< GPIO port output control register"]
pub mod octl;
#[doc = "bop (rw) register accessor: < GPIO port bit operation register\n\nYou can [`read`](crate::Reg::read) this register and get [`bop::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bop::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@bop`] module"]
#[doc(alias = "bop")]
pub type Bop = crate::Reg<bop::BopSpec>;
#[doc = "< GPIO port bit operation register"]
pub mod bop;
#[doc = "lock (rw) register accessor: < GPIO port configuration lock register\n\nYou can [`read`](crate::Reg::read) this register and get [`lock::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`lock::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@lock`] module"]
#[doc(alias = "lock")]
pub type Lock = crate::Reg<lock::LockSpec>;
#[doc = "< GPIO port configuration lock register"]
pub mod lock;
#[doc = "afsel0 (rw) register accessor: < GPIO alternate function selected register 0\n\nYou can [`read`](crate::Reg::read) this register and get [`afsel0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`afsel0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@afsel0`] module"]
#[doc(alias = "afsel0")]
pub type Afsel0 = crate::Reg<afsel0::Afsel0Spec>;
#[doc = "< GPIO alternate function selected register 0"]
pub mod afsel0;
#[doc = "afsel1 (rw) register accessor: < GPIO alternate function selected register 1\n\nYou can [`read`](crate::Reg::read) this register and get [`afsel1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`afsel1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@afsel1`] module"]
#[doc(alias = "afsel1")]
pub type Afsel1 = crate::Reg<afsel1::Afsel1Spec>;
#[doc = "< GPIO alternate function selected register 1"]
pub mod afsel1;
#[doc = "bc (rw) register accessor: < GPIO bit clear register\n\nYou can [`read`](crate::Reg::read) this register and get [`bc::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bc::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@bc`] module"]
#[doc(alias = "bc")]
pub type Bc = crate::Reg<bc::BcSpec>;
#[doc = "< GPIO bit clear register"]
pub mod bc;
#[doc = "tg (rw) register accessor: < GPIO port bit toggle register\n\nYou can [`read`](crate::Reg::read) this register and get [`tg::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tg::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tg`] module"]
#[doc(alias = "tg")]
pub type Tg = crate::Reg<tg::TgSpec>;
#[doc = "< GPIO port bit toggle register"]
pub mod tg;
