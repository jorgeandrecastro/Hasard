#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    _reserved0: [u8; 0x04],
    key: Key,
    obkey: Obkey,
    stat: Stat,
    ctl: Ctl,
    addr: Addr,
    _reserved5: [u8; 0x04],
    obstat: Obstat,
    _reserved6: [u8; 0x20],
    obr: Obr,
    obuser: Obuser,
    obwrp0: Obwrp0,
    obwrp1: Obwrp1,
    _reserved10: [u8; 0x20],
    nodec0: Nodec0,
    nodec1: Nodec1,
    nodec2: Nodec2,
    nodec3: Nodec3,
    ofrg: Ofrg,
    ofvr: Ofvr,
    _reserved16: [u8; 0x78],
    pid0: Pid0,
    pid1: Pid1,
    rft0: Rft0,
    rft1: Rft1,
    _reserved20: [u8; 0xf0],
    wft0: Wft0,
    wft1: Wft1,
    wft2: Wft2,
    wft3: Wft3,
    wft4: Wft4,
    wft5: Wft5,
    wft6: Wft6,
    wft7: Wft7,
    wft8: Wft8,
    wft9: Wft9,
    wft10: Wft10,
    wft11: Wft11,
    wft12: Wft12,
    wft13: Wft13,
    wft14: Wft14,
    wft15: Wft15,
}
impl RegisterBlock {
    #[doc = "0x04 - < FMC unlock key register"]
    #[inline(always)]
    pub const fn key(&self) -> &Key {
        &self.key
    }
    #[doc = "0x08 - < FMC option bytes unlock key register"]
    #[inline(always)]
    pub const fn obkey(&self) -> &Obkey {
        &self.obkey
    }
    #[doc = "0x0c - < FMC status register"]
    #[inline(always)]
    pub const fn stat(&self) -> &Stat {
        &self.stat
    }
    #[doc = "0x10 - < FMC control register"]
    #[inline(always)]
    pub const fn ctl(&self) -> &Ctl {
        &self.ctl
    }
    #[doc = "0x14 - < FMC address register"]
    #[inline(always)]
    pub const fn addr(&self) -> &Addr {
        &self.addr
    }
    #[doc = "0x1c - < FMC option byte status register"]
    #[inline(always)]
    pub const fn obstat(&self) -> &Obstat {
        &self.obstat
    }
    #[doc = "0x40 - < FMC option byte register"]
    #[inline(always)]
    pub const fn obr(&self) -> &Obr {
        &self.obr
    }
    #[doc = "0x44 - < FMC option byte user register"]
    #[inline(always)]
    pub const fn obuser(&self) -> &Obuser {
        &self.obuser
    }
    #[doc = "0x48 - < FMC option byte write protection area register 0"]
    #[inline(always)]
    pub const fn obwrp0(&self) -> &Obwrp0 {
        &self.obwrp0
    }
    #[doc = "0x4c - < FMC option byte write protection area register 1"]
    #[inline(always)]
    pub const fn obwrp1(&self) -> &Obwrp1 {
        &self.obwrp1
    }
    #[doc = "0x70 - < FMC NO-RTDEC region register 0"]
    #[inline(always)]
    pub const fn nodec0(&self) -> &Nodec0 {
        &self.nodec0
    }
    #[doc = "0x74 - < FMC NO-RTDEC region register 1"]
    #[inline(always)]
    pub const fn nodec1(&self) -> &Nodec1 {
        &self.nodec1
    }
    #[doc = "0x78 - < FMC NO-RTDEC region register 2"]
    #[inline(always)]
    pub const fn nodec2(&self) -> &Nodec2 {
        &self.nodec2
    }
    #[doc = "0x7c - < FMC NO-RTDEC region register 3"]
    #[inline(always)]
    pub const fn nodec3(&self) -> &Nodec3 {
        &self.nodec3
    }
    #[doc = "0x80 - < FMC offset region register"]
    #[inline(always)]
    pub const fn ofrg(&self) -> &Ofrg {
        &self.ofrg
    }
    #[doc = "0x84 - < FMC offset value register"]
    #[inline(always)]
    pub const fn ofvr(&self) -> &Ofvr {
        &self.ofvr
    }
    #[doc = "0x100 - < FMC product ID0 register"]
    #[inline(always)]
    pub const fn pid0(&self) -> &Pid0 {
        &self.pid0
    }
    #[doc = "0x104 - < FMC product ID1 register"]
    #[inline(always)]
    pub const fn pid1(&self) -> &Pid1 {
        &self.pid1
    }
    #[doc = "0x108 - < FMC RF Trim register 0"]
    #[inline(always)]
    pub const fn rft0(&self) -> &Rft0 {
        &self.rft0
    }
    #[doc = "0x10c - < FMC RF Trim register 1"]
    #[inline(always)]
    pub const fn rft1(&self) -> &Rft1 {
        &self.rft1
    }
    #[doc = "0x200 - < FMC WiFi Trim register 0"]
    #[inline(always)]
    pub const fn wft0(&self) -> &Wft0 {
        &self.wft0
    }
    #[doc = "0x204 - < FMC WiFi Trim register 1"]
    #[inline(always)]
    pub const fn wft1(&self) -> &Wft1 {
        &self.wft1
    }
    #[doc = "0x208 - < FMC WiFi Trim register 2"]
    #[inline(always)]
    pub const fn wft2(&self) -> &Wft2 {
        &self.wft2
    }
    #[doc = "0x20c - < FMC WiFi Trim register 3"]
    #[inline(always)]
    pub const fn wft3(&self) -> &Wft3 {
        &self.wft3
    }
    #[doc = "0x210 - < FMC WiFi Trim register 4"]
    #[inline(always)]
    pub const fn wft4(&self) -> &Wft4 {
        &self.wft4
    }
    #[doc = "0x214 - < FMC WiFi Trim register 5"]
    #[inline(always)]
    pub const fn wft5(&self) -> &Wft5 {
        &self.wft5
    }
    #[doc = "0x218 - < FMC WiFi Trim register 6"]
    #[inline(always)]
    pub const fn wft6(&self) -> &Wft6 {
        &self.wft6
    }
    #[doc = "0x21c - < FMC WiFi Trim register 7"]
    #[inline(always)]
    pub const fn wft7(&self) -> &Wft7 {
        &self.wft7
    }
    #[doc = "0x220 - < FMC WiFi Trim register 8"]
    #[inline(always)]
    pub const fn wft8(&self) -> &Wft8 {
        &self.wft8
    }
    #[doc = "0x224 - < FMC WiFi Trim register 9"]
    #[inline(always)]
    pub const fn wft9(&self) -> &Wft9 {
        &self.wft9
    }
    #[doc = "0x228 - < FMC WiFi Trim register 10"]
    #[inline(always)]
    pub const fn wft10(&self) -> &Wft10 {
        &self.wft10
    }
    #[doc = "0x22c - < FMC WiFi Trim register 11"]
    #[inline(always)]
    pub const fn wft11(&self) -> &Wft11 {
        &self.wft11
    }
    #[doc = "0x230 - < FMC WiFi Trim register 12"]
    #[inline(always)]
    pub const fn wft12(&self) -> &Wft12 {
        &self.wft12
    }
    #[doc = "0x234 - < FMC WiFi Trim register 13"]
    #[inline(always)]
    pub const fn wft13(&self) -> &Wft13 {
        &self.wft13
    }
    #[doc = "0x238 - < FMC WiFi Trim register 14"]
    #[inline(always)]
    pub const fn wft14(&self) -> &Wft14 {
        &self.wft14
    }
    #[doc = "0x23c - < FMC WiFi Trim register 15"]
    #[inline(always)]
    pub const fn wft15(&self) -> &Wft15 {
        &self.wft15
    }
}
#[doc = "key (rw) register accessor: < FMC unlock key register\n\nYou can [`read`](crate::Reg::read) this register and get [`key::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`key::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@key`] module"]
#[doc(alias = "key")]
pub type Key = crate::Reg<key::KeySpec>;
#[doc = "< FMC unlock key register"]
pub mod key;
#[doc = "obkey (rw) register accessor: < FMC option bytes unlock key register\n\nYou can [`read`](crate::Reg::read) this register and get [`obkey::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`obkey::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@obkey`] module"]
#[doc(alias = "obkey")]
pub type Obkey = crate::Reg<obkey::ObkeySpec>;
#[doc = "< FMC option bytes unlock key register"]
pub mod obkey;
#[doc = "stat (rw) register accessor: < FMC status register\n\nYou can [`read`](crate::Reg::read) this register and get [`stat::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`stat::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@stat`] module"]
#[doc(alias = "stat")]
pub type Stat = crate::Reg<stat::StatSpec>;
#[doc = "< FMC status register"]
pub mod stat;
#[doc = "ctl (rw) register accessor: < FMC control register\n\nYou can [`read`](crate::Reg::read) this register and get [`ctl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctl`] module"]
#[doc(alias = "ctl")]
pub type Ctl = crate::Reg<ctl::CtlSpec>;
#[doc = "< FMC control register"]
pub mod ctl;
#[doc = "addr (rw) register accessor: < FMC address register\n\nYou can [`read`](crate::Reg::read) this register and get [`addr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`addr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@addr`] module"]
#[doc(alias = "addr")]
pub type Addr = crate::Reg<addr::AddrSpec>;
#[doc = "< FMC address register"]
pub mod addr;
#[doc = "obstat (rw) register accessor: < FMC option byte status register\n\nYou can [`read`](crate::Reg::read) this register and get [`obstat::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`obstat::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@obstat`] module"]
#[doc(alias = "obstat")]
pub type Obstat = crate::Reg<obstat::ObstatSpec>;
#[doc = "< FMC option byte status register"]
pub mod obstat;
#[doc = "obr (rw) register accessor: < FMC option byte register\n\nYou can [`read`](crate::Reg::read) this register and get [`obr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`obr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@obr`] module"]
#[doc(alias = "obr")]
pub type Obr = crate::Reg<obr::ObrSpec>;
#[doc = "< FMC option byte register"]
pub mod obr;
#[doc = "obuser (rw) register accessor: < FMC option byte user register\n\nYou can [`read`](crate::Reg::read) this register and get [`obuser::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`obuser::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@obuser`] module"]
#[doc(alias = "obuser")]
pub type Obuser = crate::Reg<obuser::ObuserSpec>;
#[doc = "< FMC option byte user register"]
pub mod obuser;
#[doc = "obwrp0 (rw) register accessor: < FMC option byte write protection area register 0\n\nYou can [`read`](crate::Reg::read) this register and get [`obwrp0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`obwrp0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@obwrp0`] module"]
#[doc(alias = "obwrp0")]
pub type Obwrp0 = crate::Reg<obwrp0::Obwrp0Spec>;
#[doc = "< FMC option byte write protection area register 0"]
pub mod obwrp0;
#[doc = "obwrp1 (rw) register accessor: < FMC option byte write protection area register 1\n\nYou can [`read`](crate::Reg::read) this register and get [`obwrp1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`obwrp1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@obwrp1`] module"]
#[doc(alias = "obwrp1")]
pub type Obwrp1 = crate::Reg<obwrp1::Obwrp1Spec>;
#[doc = "< FMC option byte write protection area register 1"]
pub mod obwrp1;
#[doc = "nodec0 (rw) register accessor: < FMC NO-RTDEC region register 0\n\nYou can [`read`](crate::Reg::read) this register and get [`nodec0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`nodec0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@nodec0`] module"]
#[doc(alias = "nodec0")]
pub type Nodec0 = crate::Reg<nodec0::Nodec0Spec>;
#[doc = "< FMC NO-RTDEC region register 0"]
pub mod nodec0;
#[doc = "nodec1 (rw) register accessor: < FMC NO-RTDEC region register 1\n\nYou can [`read`](crate::Reg::read) this register and get [`nodec1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`nodec1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@nodec1`] module"]
#[doc(alias = "nodec1")]
pub type Nodec1 = crate::Reg<nodec1::Nodec1Spec>;
#[doc = "< FMC NO-RTDEC region register 1"]
pub mod nodec1;
#[doc = "nodec2 (rw) register accessor: < FMC NO-RTDEC region register 2\n\nYou can [`read`](crate::Reg::read) this register and get [`nodec2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`nodec2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@nodec2`] module"]
#[doc(alias = "nodec2")]
pub type Nodec2 = crate::Reg<nodec2::Nodec2Spec>;
#[doc = "< FMC NO-RTDEC region register 2"]
pub mod nodec2;
#[doc = "nodec3 (rw) register accessor: < FMC NO-RTDEC region register 3\n\nYou can [`read`](crate::Reg::read) this register and get [`nodec3::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`nodec3::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@nodec3`] module"]
#[doc(alias = "nodec3")]
pub type Nodec3 = crate::Reg<nodec3::Nodec3Spec>;
#[doc = "< FMC NO-RTDEC region register 3"]
pub mod nodec3;
#[doc = "ofrg (rw) register accessor: < FMC offset region register\n\nYou can [`read`](crate::Reg::read) this register and get [`ofrg::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ofrg::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ofrg`] module"]
#[doc(alias = "ofrg")]
pub type Ofrg = crate::Reg<ofrg::OfrgSpec>;
#[doc = "< FMC offset region register"]
pub mod ofrg;
#[doc = "ofvr (rw) register accessor: < FMC offset value register\n\nYou can [`read`](crate::Reg::read) this register and get [`ofvr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ofvr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ofvr`] module"]
#[doc(alias = "ofvr")]
pub type Ofvr = crate::Reg<ofvr::OfvrSpec>;
#[doc = "< FMC offset value register"]
pub mod ofvr;
#[doc = "pid0 (rw) register accessor: < FMC product ID0 register\n\nYou can [`read`](crate::Reg::read) this register and get [`pid0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pid0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pid0`] module"]
#[doc(alias = "pid0")]
pub type Pid0 = crate::Reg<pid0::Pid0Spec>;
#[doc = "< FMC product ID0 register"]
pub mod pid0;
#[doc = "pid1 (rw) register accessor: < FMC product ID1 register\n\nYou can [`read`](crate::Reg::read) this register and get [`pid1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pid1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pid1`] module"]
#[doc(alias = "pid1")]
pub type Pid1 = crate::Reg<pid1::Pid1Spec>;
#[doc = "< FMC product ID1 register"]
pub mod pid1;
#[doc = "rft0 (rw) register accessor: < FMC RF Trim register 0\n\nYou can [`read`](crate::Reg::read) this register and get [`rft0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rft0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rft0`] module"]
#[doc(alias = "rft0")]
pub type Rft0 = crate::Reg<rft0::Rft0Spec>;
#[doc = "< FMC RF Trim register 0"]
pub mod rft0;
#[doc = "rft1 (rw) register accessor: < FMC RF Trim register 1\n\nYou can [`read`](crate::Reg::read) this register and get [`rft1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rft1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rft1`] module"]
#[doc(alias = "rft1")]
pub type Rft1 = crate::Reg<rft1::Rft1Spec>;
#[doc = "< FMC RF Trim register 1"]
pub mod rft1;
#[doc = "wft0 (rw) register accessor: < FMC WiFi Trim register 0\n\nYou can [`read`](crate::Reg::read) this register and get [`wft0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wft0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wft0`] module"]
#[doc(alias = "wft0")]
pub type Wft0 = crate::Reg<wft0::Wft0Spec>;
#[doc = "< FMC WiFi Trim register 0"]
pub mod wft0;
#[doc = "wft1 (rw) register accessor: < FMC WiFi Trim register 1\n\nYou can [`read`](crate::Reg::read) this register and get [`wft1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wft1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wft1`] module"]
#[doc(alias = "wft1")]
pub type Wft1 = crate::Reg<wft1::Wft1Spec>;
#[doc = "< FMC WiFi Trim register 1"]
pub mod wft1;
#[doc = "wft2 (rw) register accessor: < FMC WiFi Trim register 2\n\nYou can [`read`](crate::Reg::read) this register and get [`wft2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wft2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wft2`] module"]
#[doc(alias = "wft2")]
pub type Wft2 = crate::Reg<wft2::Wft2Spec>;
#[doc = "< FMC WiFi Trim register 2"]
pub mod wft2;
#[doc = "wft3 (rw) register accessor: < FMC WiFi Trim register 3\n\nYou can [`read`](crate::Reg::read) this register and get [`wft3::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wft3::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wft3`] module"]
#[doc(alias = "wft3")]
pub type Wft3 = crate::Reg<wft3::Wft3Spec>;
#[doc = "< FMC WiFi Trim register 3"]
pub mod wft3;
#[doc = "wft4 (rw) register accessor: < FMC WiFi Trim register 4\n\nYou can [`read`](crate::Reg::read) this register and get [`wft4::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wft4::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wft4`] module"]
#[doc(alias = "wft4")]
pub type Wft4 = crate::Reg<wft4::Wft4Spec>;
#[doc = "< FMC WiFi Trim register 4"]
pub mod wft4;
#[doc = "wft5 (rw) register accessor: < FMC WiFi Trim register 5\n\nYou can [`read`](crate::Reg::read) this register and get [`wft5::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wft5::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wft5`] module"]
#[doc(alias = "wft5")]
pub type Wft5 = crate::Reg<wft5::Wft5Spec>;
#[doc = "< FMC WiFi Trim register 5"]
pub mod wft5;
#[doc = "wft6 (rw) register accessor: < FMC WiFi Trim register 6\n\nYou can [`read`](crate::Reg::read) this register and get [`wft6::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wft6::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wft6`] module"]
#[doc(alias = "wft6")]
pub type Wft6 = crate::Reg<wft6::Wft6Spec>;
#[doc = "< FMC WiFi Trim register 6"]
pub mod wft6;
#[doc = "wft7 (rw) register accessor: < FMC WiFi Trim register 7\n\nYou can [`read`](crate::Reg::read) this register and get [`wft7::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wft7::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wft7`] module"]
#[doc(alias = "wft7")]
pub type Wft7 = crate::Reg<wft7::Wft7Spec>;
#[doc = "< FMC WiFi Trim register 7"]
pub mod wft7;
#[doc = "wft8 (rw) register accessor: < FMC WiFi Trim register 8\n\nYou can [`read`](crate::Reg::read) this register and get [`wft8::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wft8::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wft8`] module"]
#[doc(alias = "wft8")]
pub type Wft8 = crate::Reg<wft8::Wft8Spec>;
#[doc = "< FMC WiFi Trim register 8"]
pub mod wft8;
#[doc = "wft9 (rw) register accessor: < FMC WiFi Trim register 9\n\nYou can [`read`](crate::Reg::read) this register and get [`wft9::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wft9::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wft9`] module"]
#[doc(alias = "wft9")]
pub type Wft9 = crate::Reg<wft9::Wft9Spec>;
#[doc = "< FMC WiFi Trim register 9"]
pub mod wft9;
#[doc = "wft10 (rw) register accessor: < FMC WiFi Trim register 10\n\nYou can [`read`](crate::Reg::read) this register and get [`wft10::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wft10::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wft10`] module"]
#[doc(alias = "wft10")]
pub type Wft10 = crate::Reg<wft10::Wft10Spec>;
#[doc = "< FMC WiFi Trim register 10"]
pub mod wft10;
#[doc = "wft11 (rw) register accessor: < FMC WiFi Trim register 11\n\nYou can [`read`](crate::Reg::read) this register and get [`wft11::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wft11::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wft11`] module"]
#[doc(alias = "wft11")]
pub type Wft11 = crate::Reg<wft11::Wft11Spec>;
#[doc = "< FMC WiFi Trim register 11"]
pub mod wft11;
#[doc = "wft12 (rw) register accessor: < FMC WiFi Trim register 12\n\nYou can [`read`](crate::Reg::read) this register and get [`wft12::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wft12::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wft12`] module"]
#[doc(alias = "wft12")]
pub type Wft12 = crate::Reg<wft12::Wft12Spec>;
#[doc = "< FMC WiFi Trim register 12"]
pub mod wft12;
#[doc = "wft13 (rw) register accessor: < FMC WiFi Trim register 13\n\nYou can [`read`](crate::Reg::read) this register and get [`wft13::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wft13::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wft13`] module"]
#[doc(alias = "wft13")]
pub type Wft13 = crate::Reg<wft13::Wft13Spec>;
#[doc = "< FMC WiFi Trim register 13"]
pub mod wft13;
#[doc = "wft14 (rw) register accessor: < FMC WiFi Trim register 14\n\nYou can [`read`](crate::Reg::read) this register and get [`wft14::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wft14::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wft14`] module"]
#[doc(alias = "wft14")]
pub type Wft14 = crate::Reg<wft14::Wft14Spec>;
#[doc = "< FMC WiFi Trim register 14"]
pub mod wft14;
#[doc = "wft15 (rw) register accessor: < FMC WiFi Trim register 15\n\nYou can [`read`](crate::Reg::read) this register and get [`wft15::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wft15::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wft15`] module"]
#[doc(alias = "wft15")]
pub type Wft15 = crate::Reg<wft15::Wft15Spec>;
#[doc = "< FMC WiFi Trim register 15"]
pub mod wft15;
