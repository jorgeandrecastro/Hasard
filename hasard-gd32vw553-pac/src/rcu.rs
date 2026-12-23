#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    ctl: Ctl,
    pll: Pll,
    cfg0: Cfg0,
    int: Int,
    ahb1rst: Ahb1rst,
    ahb2rst: Ahb2rst,
    ahb3rst: Ahb3rst,
    _reserved7: [u8; 0x04],
    apb1rst: Apb1rst,
    apb2rst: Apb2rst,
    _reserved9: [u8; 0x08],
    ahb1en: Ahb1en,
    ahb2en: Ahb2en,
    ahb3en: Ahb3en,
    _reserved12: [u8; 0x04],
    apb1en: Apb1en,
    apb2en: Apb2en,
    _reserved14: [u8; 0x08],
    ahb1spen: Ahb1spen,
    _reserved15: [u8; 0x1c],
    bdctl: Bdctl,
    rstsck: Rstsck,
    _reserved17: [u8; 0x0c],
    plldigcfg0: Plldigcfg0,
    _reserved18: [u8; 0x04],
    cfg1: Cfg1,
    addctl: Addctl,
    plldigcfg1: Plldigcfg1,
    _reserved21: [u8; 0x68],
    vkey: Vkey,
    _reserved22: [u8; 0x30],
    dsv: Dsv,
}
impl RegisterBlock {
    #[doc = "0x00 - < control register"]
    #[inline(always)]
    pub const fn ctl(&self) -> &Ctl {
        &self.ctl
    }
    #[doc = "0x04 - < PLL register"]
    #[inline(always)]
    pub const fn pll(&self) -> &Pll {
        &self.pll
    }
    #[doc = "0x08 - < clock configuration register 0"]
    #[inline(always)]
    pub const fn cfg0(&self) -> &Cfg0 {
        &self.cfg0
    }
    #[doc = "0x0c - < clock interrupt register"]
    #[inline(always)]
    pub const fn int(&self) -> &Int {
        &self.int
    }
    #[doc = "0x10 - < AHB1 reset register"]
    #[inline(always)]
    pub const fn ahb1rst(&self) -> &Ahb1rst {
        &self.ahb1rst
    }
    #[doc = "0x14 - < AHB2 reset register"]
    #[inline(always)]
    pub const fn ahb2rst(&self) -> &Ahb2rst {
        &self.ahb2rst
    }
    #[doc = "0x18 - < AHB3 reset register"]
    #[inline(always)]
    pub const fn ahb3rst(&self) -> &Ahb3rst {
        &self.ahb3rst
    }
    #[doc = "0x20 - < APB1 reset register"]
    #[inline(always)]
    pub const fn apb1rst(&self) -> &Apb1rst {
        &self.apb1rst
    }
    #[doc = "0x24 - < APB2 reset register"]
    #[inline(always)]
    pub const fn apb2rst(&self) -> &Apb2rst {
        &self.apb2rst
    }
    #[doc = "0x30 - < AHB1 enable register"]
    #[inline(always)]
    pub const fn ahb1en(&self) -> &Ahb1en {
        &self.ahb1en
    }
    #[doc = "0x34 - < AHB2 enable register"]
    #[inline(always)]
    pub const fn ahb2en(&self) -> &Ahb2en {
        &self.ahb2en
    }
    #[doc = "0x38 - < AHB3 enable register"]
    #[inline(always)]
    pub const fn ahb3en(&self) -> &Ahb3en {
        &self.ahb3en
    }
    #[doc = "0x40 - < APB1 enable register"]
    #[inline(always)]
    pub const fn apb1en(&self) -> &Apb1en {
        &self.apb1en
    }
    #[doc = "0x44 - < APB2 enable register"]
    #[inline(always)]
    pub const fn apb2en(&self) -> &Apb2en {
        &self.apb2en
    }
    #[doc = "0x50 - < AHB1 sleep mode enable register"]
    #[inline(always)]
    pub const fn ahb1spen(&self) -> &Ahb1spen {
        &self.ahb1spen
    }
    #[doc = "0x70 - < backup domain control register"]
    #[inline(always)]
    pub const fn bdctl(&self) -> &Bdctl {
        &self.bdctl
    }
    #[doc = "0x74 - < reset source / clock register"]
    #[inline(always)]
    pub const fn rstsck(&self) -> &Rstsck {
        &self.rstsck
    }
    #[doc = "0x84 - < PLLDIG clock configuration register"]
    #[inline(always)]
    pub const fn plldigcfg0(&self) -> &Plldigcfg0 {
        &self.plldigcfg0
    }
    #[doc = "0x8c - < clock configuration register 1"]
    #[inline(always)]
    pub const fn cfg1(&self) -> &Cfg1 {
        &self.cfg1
    }
    #[doc = "0x90 - < additional clock control register"]
    #[inline(always)]
    pub const fn addctl(&self) -> &Addctl {
        &self.addctl
    }
    #[doc = "0x94 - < PLLDIG configuration register"]
    #[inline(always)]
    pub const fn plldigcfg1(&self) -> &Plldigcfg1 {
        &self.plldigcfg1
    }
    #[doc = "0x100 - < voltage key register"]
    #[inline(always)]
    pub const fn vkey(&self) -> &Vkey {
        &self.vkey
    }
    #[doc = "0x134 - < deep-sleep mode voltage register"]
    #[inline(always)]
    pub const fn dsv(&self) -> &Dsv {
        &self.dsv
    }
}
#[doc = "ctl (rw) register accessor: < control register\n\nYou can [`read`](crate::Reg::read) this register and get [`ctl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctl`] module"]
#[doc(alias = "ctl")]
pub type Ctl = crate::Reg<ctl::CtlSpec>;
#[doc = "< control register"]
pub mod ctl;
#[doc = "pll (rw) register accessor: < PLL register\n\nYou can [`read`](crate::Reg::read) this register and get [`pll::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pll::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pll`] module"]
#[doc(alias = "pll")]
pub type Pll = crate::Reg<pll::PllSpec>;
#[doc = "< PLL register"]
pub mod pll;
#[doc = "cfg0 (rw) register accessor: < clock configuration register 0\n\nYou can [`read`](crate::Reg::read) this register and get [`cfg0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cfg0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cfg0`] module"]
#[doc(alias = "cfg0")]
pub type Cfg0 = crate::Reg<cfg0::Cfg0Spec>;
#[doc = "< clock configuration register 0"]
pub mod cfg0;
#[doc = "int (rw) register accessor: < clock interrupt register\n\nYou can [`read`](crate::Reg::read) this register and get [`int::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`int::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@int`] module"]
#[doc(alias = "int")]
pub type Int = crate::Reg<int::IntSpec>;
#[doc = "< clock interrupt register"]
pub mod int;
#[doc = "ahb1rst (rw) register accessor: < AHB1 reset register\n\nYou can [`read`](crate::Reg::read) this register and get [`ahb1rst::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ahb1rst::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ahb1rst`] module"]
#[doc(alias = "ahb1rst")]
pub type Ahb1rst = crate::Reg<ahb1rst::Ahb1rstSpec>;
#[doc = "< AHB1 reset register"]
pub mod ahb1rst;
#[doc = "ahb2rst (rw) register accessor: < AHB2 reset register\n\nYou can [`read`](crate::Reg::read) this register and get [`ahb2rst::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ahb2rst::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ahb2rst`] module"]
#[doc(alias = "ahb2rst")]
pub type Ahb2rst = crate::Reg<ahb2rst::Ahb2rstSpec>;
#[doc = "< AHB2 reset register"]
pub mod ahb2rst;
#[doc = "ahb3rst (rw) register accessor: < AHB3 reset register\n\nYou can [`read`](crate::Reg::read) this register and get [`ahb3rst::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ahb3rst::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ahb3rst`] module"]
#[doc(alias = "ahb3rst")]
pub type Ahb3rst = crate::Reg<ahb3rst::Ahb3rstSpec>;
#[doc = "< AHB3 reset register"]
pub mod ahb3rst;
#[doc = "apb1rst (rw) register accessor: < APB1 reset register\n\nYou can [`read`](crate::Reg::read) this register and get [`apb1rst::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`apb1rst::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@apb1rst`] module"]
#[doc(alias = "apb1rst")]
pub type Apb1rst = crate::Reg<apb1rst::Apb1rstSpec>;
#[doc = "< APB1 reset register"]
pub mod apb1rst;
#[doc = "apb2rst (rw) register accessor: < APB2 reset register\n\nYou can [`read`](crate::Reg::read) this register and get [`apb2rst::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`apb2rst::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@apb2rst`] module"]
#[doc(alias = "apb2rst")]
pub type Apb2rst = crate::Reg<apb2rst::Apb2rstSpec>;
#[doc = "< APB2 reset register"]
pub mod apb2rst;
#[doc = "ahb1en (rw) register accessor: < AHB1 enable register\n\nYou can [`read`](crate::Reg::read) this register and get [`ahb1en::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ahb1en::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ahb1en`] module"]
#[doc(alias = "ahb1en")]
pub type Ahb1en = crate::Reg<ahb1en::Ahb1enSpec>;
#[doc = "< AHB1 enable register"]
pub mod ahb1en;
#[doc = "ahb2en (rw) register accessor: < AHB2 enable register\n\nYou can [`read`](crate::Reg::read) this register and get [`ahb2en::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ahb2en::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ahb2en`] module"]
#[doc(alias = "ahb2en")]
pub type Ahb2en = crate::Reg<ahb2en::Ahb2enSpec>;
#[doc = "< AHB2 enable register"]
pub mod ahb2en;
#[doc = "ahb3en (rw) register accessor: < AHB3 enable register\n\nYou can [`read`](crate::Reg::read) this register and get [`ahb3en::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ahb3en::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ahb3en`] module"]
#[doc(alias = "ahb3en")]
pub type Ahb3en = crate::Reg<ahb3en::Ahb3enSpec>;
#[doc = "< AHB3 enable register"]
pub mod ahb3en;
#[doc = "apb1en (rw) register accessor: < APB1 enable register\n\nYou can [`read`](crate::Reg::read) this register and get [`apb1en::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`apb1en::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@apb1en`] module"]
#[doc(alias = "apb1en")]
pub type Apb1en = crate::Reg<apb1en::Apb1enSpec>;
#[doc = "< APB1 enable register"]
pub mod apb1en;
#[doc = "apb2en (rw) register accessor: < APB2 enable register\n\nYou can [`read`](crate::Reg::read) this register and get [`apb2en::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`apb2en::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@apb2en`] module"]
#[doc(alias = "apb2en")]
pub type Apb2en = crate::Reg<apb2en::Apb2enSpec>;
#[doc = "< APB2 enable register"]
pub mod apb2en;
#[doc = "ahb1spen (rw) register accessor: < AHB1 sleep mode enable register\n\nYou can [`read`](crate::Reg::read) this register and get [`ahb1spen::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ahb1spen::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ahb1spen`] module"]
#[doc(alias = "ahb1spen")]
pub type Ahb1spen = crate::Reg<ahb1spen::Ahb1spenSpec>;
#[doc = "< AHB1 sleep mode enable register"]
pub mod ahb1spen;
#[doc = "bdctl (rw) register accessor: < backup domain control register\n\nYou can [`read`](crate::Reg::read) this register and get [`bdctl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bdctl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@bdctl`] module"]
#[doc(alias = "bdctl")]
pub type Bdctl = crate::Reg<bdctl::BdctlSpec>;
#[doc = "< backup domain control register"]
pub mod bdctl;
#[doc = "rstsck (rw) register accessor: < reset source / clock register\n\nYou can [`read`](crate::Reg::read) this register and get [`rstsck::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rstsck::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rstsck`] module"]
#[doc(alias = "rstsck")]
pub type Rstsck = crate::Reg<rstsck::RstsckSpec>;
#[doc = "< reset source / clock register"]
pub mod rstsck;
#[doc = "plldigcfg0 (rw) register accessor: < PLLDIG clock configuration register\n\nYou can [`read`](crate::Reg::read) this register and get [`plldigcfg0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`plldigcfg0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@plldigcfg0`] module"]
#[doc(alias = "plldigcfg0")]
pub type Plldigcfg0 = crate::Reg<plldigcfg0::Plldigcfg0Spec>;
#[doc = "< PLLDIG clock configuration register"]
pub mod plldigcfg0;
#[doc = "cfg1 (rw) register accessor: < clock configuration register 1\n\nYou can [`read`](crate::Reg::read) this register and get [`cfg1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cfg1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cfg1`] module"]
#[doc(alias = "cfg1")]
pub type Cfg1 = crate::Reg<cfg1::Cfg1Spec>;
#[doc = "< clock configuration register 1"]
pub mod cfg1;
#[doc = "addctl (rw) register accessor: < additional clock control register\n\nYou can [`read`](crate::Reg::read) this register and get [`addctl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`addctl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@addctl`] module"]
#[doc(alias = "addctl")]
pub type Addctl = crate::Reg<addctl::AddctlSpec>;
#[doc = "< additional clock control register"]
pub mod addctl;
#[doc = "plldigcfg1 (rw) register accessor: < PLLDIG configuration register\n\nYou can [`read`](crate::Reg::read) this register and get [`plldigcfg1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`plldigcfg1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@plldigcfg1`] module"]
#[doc(alias = "plldigcfg1")]
pub type Plldigcfg1 = crate::Reg<plldigcfg1::Plldigcfg1Spec>;
#[doc = "< PLLDIG configuration register"]
pub mod plldigcfg1;
#[doc = "vkey (rw) register accessor: < voltage key register\n\nYou can [`read`](crate::Reg::read) this register and get [`vkey::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`vkey::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@vkey`] module"]
#[doc(alias = "vkey")]
pub type Vkey = crate::Reg<vkey::VkeySpec>;
#[doc = "< voltage key register"]
pub mod vkey;
#[doc = "dsv (rw) register accessor: < deep-sleep mode voltage register\n\nYou can [`read`](crate::Reg::read) this register and get [`dsv::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dsv::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dsv`] module"]
#[doc(alias = "dsv")]
pub type Dsv = crate::Reg<dsv::DsvSpec>;
#[doc = "< deep-sleep mode voltage register"]
pub mod dsv;
