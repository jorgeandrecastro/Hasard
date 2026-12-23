#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    cs: Cs,
    addr: Addr,
    ctl0: Ctl0,
    ctl1: Ctl1,
    fpctl: Fpctl,
    userctl: Userctl,
    res0: Res0,
    res1: Res1,
    res2: Res2,
    aeskey0: Aeskey0,
    aeskey1: Aeskey1,
    aeskey2: Aeskey2,
    aeskey3: Aeskey3,
    rotpkkey0: Rotpkkey0,
    rotpkkey1: Rotpkkey1,
    rotpkkey2: Rotpkkey2,
    rotpkkey3: Rotpkkey3,
    rotpkkey4: Rotpkkey4,
    rotpkkey5: Rotpkkey5,
    rotpkkey6: Rotpkkey6,
    rotpkkey7: Rotpkkey7,
    puid0: Puid0,
    puid1: Puid1,
    puid2: Puid2,
    puid3: Puid3,
    hukkey0: Hukkey0,
    hukkey1: Hukkey1,
    hukkey2: Hukkey2,
    hukkey3: Hukkey3,
    user_data0: UserData0,
    user_data1: UserData1,
    user_data2: UserData2,
    user_data3: UserData3,
    user_data4: UserData4,
    user_data5: UserData5,
    user_data6: UserData6,
    user_data7: UserData7,
    _reserved37: [u8; 0x90],
    bootaddr: Bootaddr,
}
impl RegisterBlock {
    #[doc = "0x00 - < EFUSE control and status register"]
    #[inline(always)]
    pub const fn cs(&self) -> &Cs {
        &self.cs
    }
    #[doc = "0x04 - < EFUSE address register"]
    #[inline(always)]
    pub const fn addr(&self) -> &Addr {
        &self.addr
    }
    #[doc = "0x08 - < EFUSE control 0 register"]
    #[inline(always)]
    pub const fn ctl0(&self) -> &Ctl0 {
        &self.ctl0
    }
    #[doc = "0x0c - < EFUSE control 1 register"]
    #[inline(always)]
    pub const fn ctl1(&self) -> &Ctl1 {
        &self.ctl1
    }
    #[doc = "0x10 - < EFUSE flash protection control register"]
    #[inline(always)]
    pub const fn fpctl(&self) -> &Fpctl {
        &self.fpctl
    }
    #[doc = "0x14 - < EFUSE user control register"]
    #[inline(always)]
    pub const fn userctl(&self) -> &Userctl {
        &self.userctl
    }
    #[doc = "0x18 - < EFUSE reserved register0"]
    #[inline(always)]
    pub const fn res0(&self) -> &Res0 {
        &self.res0
    }
    #[doc = "0x1c - < EFUSE reserved register1"]
    #[inline(always)]
    pub const fn res1(&self) -> &Res1 {
        &self.res1
    }
    #[doc = "0x20 - < EFUSE reserved register2"]
    #[inline(always)]
    pub const fn res2(&self) -> &Res2 {
        &self.res2
    }
    #[doc = "0x24 - < EFUSE firmware AES key register0"]
    #[inline(always)]
    pub const fn aeskey0(&self) -> &Aeskey0 {
        &self.aeskey0
    }
    #[doc = "0x28 - < EFUSE firmware AES key register1"]
    #[inline(always)]
    pub const fn aeskey1(&self) -> &Aeskey1 {
        &self.aeskey1
    }
    #[doc = "0x2c - < EFUSE firmware AES key register2"]
    #[inline(always)]
    pub const fn aeskey2(&self) -> &Aeskey2 {
        &self.aeskey2
    }
    #[doc = "0x30 - < EFUSE firmware AES key register3"]
    #[inline(always)]
    pub const fn aeskey3(&self) -> &Aeskey3 {
        &self.aeskey3
    }
    #[doc = "0x34 - < EFUSE RoTPK key register0"]
    #[inline(always)]
    pub const fn rotpkkey0(&self) -> &Rotpkkey0 {
        &self.rotpkkey0
    }
    #[doc = "0x38 - < EFUSE RoTPK key register1"]
    #[inline(always)]
    pub const fn rotpkkey1(&self) -> &Rotpkkey1 {
        &self.rotpkkey1
    }
    #[doc = "0x3c - < EFUSE RoTPK key register2"]
    #[inline(always)]
    pub const fn rotpkkey2(&self) -> &Rotpkkey2 {
        &self.rotpkkey2
    }
    #[doc = "0x40 - < EFUSE RoTPK key register3"]
    #[inline(always)]
    pub const fn rotpkkey3(&self) -> &Rotpkkey3 {
        &self.rotpkkey3
    }
    #[doc = "0x44 - < EFUSE RoTPK key register4"]
    #[inline(always)]
    pub const fn rotpkkey4(&self) -> &Rotpkkey4 {
        &self.rotpkkey4
    }
    #[doc = "0x48 - < EFUSE RoTPK key register5"]
    #[inline(always)]
    pub const fn rotpkkey5(&self) -> &Rotpkkey5 {
        &self.rotpkkey5
    }
    #[doc = "0x4c - < EFUSE RoTPK key register6"]
    #[inline(always)]
    pub const fn rotpkkey6(&self) -> &Rotpkkey6 {
        &self.rotpkkey6
    }
    #[doc = "0x50 - < EFUSE RoTPK key register7"]
    #[inline(always)]
    pub const fn rotpkkey7(&self) -> &Rotpkkey7 {
        &self.rotpkkey7
    }
    #[doc = "0x54 - < EFUSE product UID register0"]
    #[inline(always)]
    pub const fn puid0(&self) -> &Puid0 {
        &self.puid0
    }
    #[doc = "0x58 - < EFUSE product UID register1"]
    #[inline(always)]
    pub const fn puid1(&self) -> &Puid1 {
        &self.puid1
    }
    #[doc = "0x5c - < EFUSE product UID register2"]
    #[inline(always)]
    pub const fn puid2(&self) -> &Puid2 {
        &self.puid2
    }
    #[doc = "0x60 - < EFUSE product UID register3"]
    #[inline(always)]
    pub const fn puid3(&self) -> &Puid3 {
        &self.puid3
    }
    #[doc = "0x64 - < EFUSE HUK key register0"]
    #[inline(always)]
    pub const fn hukkey0(&self) -> &Hukkey0 {
        &self.hukkey0
    }
    #[doc = "0x68 - < EFUSE HUK key register1"]
    #[inline(always)]
    pub const fn hukkey1(&self) -> &Hukkey1 {
        &self.hukkey1
    }
    #[doc = "0x6c - < EFUSE HUK key register2"]
    #[inline(always)]
    pub const fn hukkey2(&self) -> &Hukkey2 {
        &self.hukkey2
    }
    #[doc = "0x70 - < EFUSE HUK key register3"]
    #[inline(always)]
    pub const fn hukkey3(&self) -> &Hukkey3 {
        &self.hukkey3
    }
    #[doc = "0x74 - < EFUSE user data register0"]
    #[inline(always)]
    pub const fn user_data0(&self) -> &UserData0 {
        &self.user_data0
    }
    #[doc = "0x78 - < EFUSE user data register1"]
    #[inline(always)]
    pub const fn user_data1(&self) -> &UserData1 {
        &self.user_data1
    }
    #[doc = "0x7c - < EFUSE user data register2"]
    #[inline(always)]
    pub const fn user_data2(&self) -> &UserData2 {
        &self.user_data2
    }
    #[doc = "0x80 - < EFUSE user data register3"]
    #[inline(always)]
    pub const fn user_data3(&self) -> &UserData3 {
        &self.user_data3
    }
    #[doc = "0x84 - < EFUSE user data register4"]
    #[inline(always)]
    pub const fn user_data4(&self) -> &UserData4 {
        &self.user_data4
    }
    #[doc = "0x88 - < EFUSE user data register5"]
    #[inline(always)]
    pub const fn user_data5(&self) -> &UserData5 {
        &self.user_data5
    }
    #[doc = "0x8c - < EFUSE user data register6"]
    #[inline(always)]
    pub const fn user_data6(&self) -> &UserData6 {
        &self.user_data6
    }
    #[doc = "0x90 - < EFUSE user data register7"]
    #[inline(always)]
    pub const fn user_data7(&self) -> &UserData7 {
        &self.user_data7
    }
    #[doc = "0x124 - < EFUSE boot address register"]
    #[inline(always)]
    pub const fn bootaddr(&self) -> &Bootaddr {
        &self.bootaddr
    }
}
#[doc = "cs (rw) register accessor: < EFUSE control and status register\n\nYou can [`read`](crate::Reg::read) this register and get [`cs::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cs::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cs`] module"]
#[doc(alias = "cs")]
pub type Cs = crate::Reg<cs::CsSpec>;
#[doc = "< EFUSE control and status register"]
pub mod cs;
#[doc = "addr (rw) register accessor: < EFUSE address register\n\nYou can [`read`](crate::Reg::read) this register and get [`addr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`addr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@addr`] module"]
#[doc(alias = "addr")]
pub type Addr = crate::Reg<addr::AddrSpec>;
#[doc = "< EFUSE address register"]
pub mod addr;
#[doc = "ctl0 (rw) register accessor: < EFUSE control 0 register\n\nYou can [`read`](crate::Reg::read) this register and get [`ctl0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctl0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctl0`] module"]
#[doc(alias = "ctl0")]
pub type Ctl0 = crate::Reg<ctl0::Ctl0Spec>;
#[doc = "< EFUSE control 0 register"]
pub mod ctl0;
#[doc = "ctl1 (rw) register accessor: < EFUSE control 1 register\n\nYou can [`read`](crate::Reg::read) this register and get [`ctl1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctl1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctl1`] module"]
#[doc(alias = "ctl1")]
pub type Ctl1 = crate::Reg<ctl1::Ctl1Spec>;
#[doc = "< EFUSE control 1 register"]
pub mod ctl1;
#[doc = "fpctl (rw) register accessor: < EFUSE flash protection control register\n\nYou can [`read`](crate::Reg::read) this register and get [`fpctl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`fpctl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@fpctl`] module"]
#[doc(alias = "fpctl")]
pub type Fpctl = crate::Reg<fpctl::FpctlSpec>;
#[doc = "< EFUSE flash protection control register"]
pub mod fpctl;
#[doc = "userctl (rw) register accessor: < EFUSE user control register\n\nYou can [`read`](crate::Reg::read) this register and get [`userctl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`userctl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@userctl`] module"]
#[doc(alias = "userctl")]
pub type Userctl = crate::Reg<userctl::UserctlSpec>;
#[doc = "< EFUSE user control register"]
pub mod userctl;
#[doc = "res0 (rw) register accessor: < EFUSE reserved register0\n\nYou can [`read`](crate::Reg::read) this register and get [`res0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`res0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@res0`] module"]
#[doc(alias = "res0")]
pub type Res0 = crate::Reg<res0::Res0Spec>;
#[doc = "< EFUSE reserved register0"]
pub mod res0;
#[doc = "res1 (rw) register accessor: < EFUSE reserved register1\n\nYou can [`read`](crate::Reg::read) this register and get [`res1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`res1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@res1`] module"]
#[doc(alias = "res1")]
pub type Res1 = crate::Reg<res1::Res1Spec>;
#[doc = "< EFUSE reserved register1"]
pub mod res1;
#[doc = "res2 (rw) register accessor: < EFUSE reserved register2\n\nYou can [`read`](crate::Reg::read) this register and get [`res2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`res2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@res2`] module"]
#[doc(alias = "res2")]
pub type Res2 = crate::Reg<res2::Res2Spec>;
#[doc = "< EFUSE reserved register2"]
pub mod res2;
#[doc = "aeskey0 (rw) register accessor: < EFUSE firmware AES key register0\n\nYou can [`read`](crate::Reg::read) this register and get [`aeskey0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`aeskey0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@aeskey0`] module"]
#[doc(alias = "aeskey0")]
pub type Aeskey0 = crate::Reg<aeskey0::Aeskey0Spec>;
#[doc = "< EFUSE firmware AES key register0"]
pub mod aeskey0;
#[doc = "aeskey1 (rw) register accessor: < EFUSE firmware AES key register1\n\nYou can [`read`](crate::Reg::read) this register and get [`aeskey1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`aeskey1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@aeskey1`] module"]
#[doc(alias = "aeskey1")]
pub type Aeskey1 = crate::Reg<aeskey1::Aeskey1Spec>;
#[doc = "< EFUSE firmware AES key register1"]
pub mod aeskey1;
#[doc = "aeskey2 (rw) register accessor: < EFUSE firmware AES key register2\n\nYou can [`read`](crate::Reg::read) this register and get [`aeskey2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`aeskey2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@aeskey2`] module"]
#[doc(alias = "aeskey2")]
pub type Aeskey2 = crate::Reg<aeskey2::Aeskey2Spec>;
#[doc = "< EFUSE firmware AES key register2"]
pub mod aeskey2;
#[doc = "aeskey3 (rw) register accessor: < EFUSE firmware AES key register3\n\nYou can [`read`](crate::Reg::read) this register and get [`aeskey3::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`aeskey3::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@aeskey3`] module"]
#[doc(alias = "aeskey3")]
pub type Aeskey3 = crate::Reg<aeskey3::Aeskey3Spec>;
#[doc = "< EFUSE firmware AES key register3"]
pub mod aeskey3;
#[doc = "rotpkkey0 (rw) register accessor: < EFUSE RoTPK key register0\n\nYou can [`read`](crate::Reg::read) this register and get [`rotpkkey0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rotpkkey0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rotpkkey0`] module"]
#[doc(alias = "rotpkkey0")]
pub type Rotpkkey0 = crate::Reg<rotpkkey0::Rotpkkey0Spec>;
#[doc = "< EFUSE RoTPK key register0"]
pub mod rotpkkey0;
#[doc = "rotpkkey1 (rw) register accessor: < EFUSE RoTPK key register1\n\nYou can [`read`](crate::Reg::read) this register and get [`rotpkkey1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rotpkkey1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rotpkkey1`] module"]
#[doc(alias = "rotpkkey1")]
pub type Rotpkkey1 = crate::Reg<rotpkkey1::Rotpkkey1Spec>;
#[doc = "< EFUSE RoTPK key register1"]
pub mod rotpkkey1;
#[doc = "rotpkkey2 (rw) register accessor: < EFUSE RoTPK key register2\n\nYou can [`read`](crate::Reg::read) this register and get [`rotpkkey2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rotpkkey2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rotpkkey2`] module"]
#[doc(alias = "rotpkkey2")]
pub type Rotpkkey2 = crate::Reg<rotpkkey2::Rotpkkey2Spec>;
#[doc = "< EFUSE RoTPK key register2"]
pub mod rotpkkey2;
#[doc = "rotpkkey3 (rw) register accessor: < EFUSE RoTPK key register3\n\nYou can [`read`](crate::Reg::read) this register and get [`rotpkkey3::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rotpkkey3::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rotpkkey3`] module"]
#[doc(alias = "rotpkkey3")]
pub type Rotpkkey3 = crate::Reg<rotpkkey3::Rotpkkey3Spec>;
#[doc = "< EFUSE RoTPK key register3"]
pub mod rotpkkey3;
#[doc = "rotpkkey4 (rw) register accessor: < EFUSE RoTPK key register4\n\nYou can [`read`](crate::Reg::read) this register and get [`rotpkkey4::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rotpkkey4::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rotpkkey4`] module"]
#[doc(alias = "rotpkkey4")]
pub type Rotpkkey4 = crate::Reg<rotpkkey4::Rotpkkey4Spec>;
#[doc = "< EFUSE RoTPK key register4"]
pub mod rotpkkey4;
#[doc = "rotpkkey5 (rw) register accessor: < EFUSE RoTPK key register5\n\nYou can [`read`](crate::Reg::read) this register and get [`rotpkkey5::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rotpkkey5::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rotpkkey5`] module"]
#[doc(alias = "rotpkkey5")]
pub type Rotpkkey5 = crate::Reg<rotpkkey5::Rotpkkey5Spec>;
#[doc = "< EFUSE RoTPK key register5"]
pub mod rotpkkey5;
#[doc = "rotpkkey6 (rw) register accessor: < EFUSE RoTPK key register6\n\nYou can [`read`](crate::Reg::read) this register and get [`rotpkkey6::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rotpkkey6::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rotpkkey6`] module"]
#[doc(alias = "rotpkkey6")]
pub type Rotpkkey6 = crate::Reg<rotpkkey6::Rotpkkey6Spec>;
#[doc = "< EFUSE RoTPK key register6"]
pub mod rotpkkey6;
#[doc = "rotpkkey7 (rw) register accessor: < EFUSE RoTPK key register7\n\nYou can [`read`](crate::Reg::read) this register and get [`rotpkkey7::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rotpkkey7::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rotpkkey7`] module"]
#[doc(alias = "rotpkkey7")]
pub type Rotpkkey7 = crate::Reg<rotpkkey7::Rotpkkey7Spec>;
#[doc = "< EFUSE RoTPK key register7"]
pub mod rotpkkey7;
#[doc = "puid0 (rw) register accessor: < EFUSE product UID register0\n\nYou can [`read`](crate::Reg::read) this register and get [`puid0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`puid0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@puid0`] module"]
#[doc(alias = "puid0")]
pub type Puid0 = crate::Reg<puid0::Puid0Spec>;
#[doc = "< EFUSE product UID register0"]
pub mod puid0;
#[doc = "puid1 (rw) register accessor: < EFUSE product UID register1\n\nYou can [`read`](crate::Reg::read) this register and get [`puid1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`puid1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@puid1`] module"]
#[doc(alias = "puid1")]
pub type Puid1 = crate::Reg<puid1::Puid1Spec>;
#[doc = "< EFUSE product UID register1"]
pub mod puid1;
#[doc = "puid2 (rw) register accessor: < EFUSE product UID register2\n\nYou can [`read`](crate::Reg::read) this register and get [`puid2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`puid2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@puid2`] module"]
#[doc(alias = "puid2")]
pub type Puid2 = crate::Reg<puid2::Puid2Spec>;
#[doc = "< EFUSE product UID register2"]
pub mod puid2;
#[doc = "puid3 (rw) register accessor: < EFUSE product UID register3\n\nYou can [`read`](crate::Reg::read) this register and get [`puid3::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`puid3::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@puid3`] module"]
#[doc(alias = "puid3")]
pub type Puid3 = crate::Reg<puid3::Puid3Spec>;
#[doc = "< EFUSE product UID register3"]
pub mod puid3;
#[doc = "hukkey0 (rw) register accessor: < EFUSE HUK key register0\n\nYou can [`read`](crate::Reg::read) this register and get [`hukkey0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`hukkey0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@hukkey0`] module"]
#[doc(alias = "hukkey0")]
pub type Hukkey0 = crate::Reg<hukkey0::Hukkey0Spec>;
#[doc = "< EFUSE HUK key register0"]
pub mod hukkey0;
#[doc = "hukkey1 (rw) register accessor: < EFUSE HUK key register1\n\nYou can [`read`](crate::Reg::read) this register and get [`hukkey1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`hukkey1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@hukkey1`] module"]
#[doc(alias = "hukkey1")]
pub type Hukkey1 = crate::Reg<hukkey1::Hukkey1Spec>;
#[doc = "< EFUSE HUK key register1"]
pub mod hukkey1;
#[doc = "hukkey2 (rw) register accessor: < EFUSE HUK key register2\n\nYou can [`read`](crate::Reg::read) this register and get [`hukkey2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`hukkey2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@hukkey2`] module"]
#[doc(alias = "hukkey2")]
pub type Hukkey2 = crate::Reg<hukkey2::Hukkey2Spec>;
#[doc = "< EFUSE HUK key register2"]
pub mod hukkey2;
#[doc = "hukkey3 (rw) register accessor: < EFUSE HUK key register3\n\nYou can [`read`](crate::Reg::read) this register and get [`hukkey3::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`hukkey3::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@hukkey3`] module"]
#[doc(alias = "hukkey3")]
pub type Hukkey3 = crate::Reg<hukkey3::Hukkey3Spec>;
#[doc = "< EFUSE HUK key register3"]
pub mod hukkey3;
#[doc = "user_data0 (rw) register accessor: < EFUSE user data register0\n\nYou can [`read`](crate::Reg::read) this register and get [`user_data0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`user_data0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@user_data0`] module"]
#[doc(alias = "user_data0")]
pub type UserData0 = crate::Reg<user_data0::UserData0Spec>;
#[doc = "< EFUSE user data register0"]
pub mod user_data0;
#[doc = "user_data1 (rw) register accessor: < EFUSE user data register1\n\nYou can [`read`](crate::Reg::read) this register and get [`user_data1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`user_data1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@user_data1`] module"]
#[doc(alias = "user_data1")]
pub type UserData1 = crate::Reg<user_data1::UserData1Spec>;
#[doc = "< EFUSE user data register1"]
pub mod user_data1;
#[doc = "user_data2 (rw) register accessor: < EFUSE user data register2\n\nYou can [`read`](crate::Reg::read) this register and get [`user_data2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`user_data2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@user_data2`] module"]
#[doc(alias = "user_data2")]
pub type UserData2 = crate::Reg<user_data2::UserData2Spec>;
#[doc = "< EFUSE user data register2"]
pub mod user_data2;
#[doc = "user_data3 (rw) register accessor: < EFUSE user data register3\n\nYou can [`read`](crate::Reg::read) this register and get [`user_data3::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`user_data3::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@user_data3`] module"]
#[doc(alias = "user_data3")]
pub type UserData3 = crate::Reg<user_data3::UserData3Spec>;
#[doc = "< EFUSE user data register3"]
pub mod user_data3;
#[doc = "user_data4 (rw) register accessor: < EFUSE user data register4\n\nYou can [`read`](crate::Reg::read) this register and get [`user_data4::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`user_data4::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@user_data4`] module"]
#[doc(alias = "user_data4")]
pub type UserData4 = crate::Reg<user_data4::UserData4Spec>;
#[doc = "< EFUSE user data register4"]
pub mod user_data4;
#[doc = "user_data5 (rw) register accessor: < EFUSE user data register5\n\nYou can [`read`](crate::Reg::read) this register and get [`user_data5::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`user_data5::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@user_data5`] module"]
#[doc(alias = "user_data5")]
pub type UserData5 = crate::Reg<user_data5::UserData5Spec>;
#[doc = "< EFUSE user data register5"]
pub mod user_data5;
#[doc = "user_data6 (rw) register accessor: < EFUSE user data register6\n\nYou can [`read`](crate::Reg::read) this register and get [`user_data6::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`user_data6::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@user_data6`] module"]
#[doc(alias = "user_data6")]
pub type UserData6 = crate::Reg<user_data6::UserData6Spec>;
#[doc = "< EFUSE user data register6"]
pub mod user_data6;
#[doc = "user_data7 (rw) register accessor: < EFUSE user data register7\n\nYou can [`read`](crate::Reg::read) this register and get [`user_data7::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`user_data7::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@user_data7`] module"]
#[doc(alias = "user_data7")]
pub type UserData7 = crate::Reg<user_data7::UserData7Spec>;
#[doc = "< EFUSE user data register7"]
pub mod user_data7;
#[doc = "bootaddr (rw) register accessor: < EFUSE boot address register\n\nYou can [`read`](crate::Reg::read) this register and get [`bootaddr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bootaddr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@bootaddr`] module"]
#[doc(alias = "bootaddr")]
pub type Bootaddr = crate::Reg<bootaddr::BootaddrSpec>;
#[doc = "< EFUSE boot address register"]
pub mod bootaddr;
