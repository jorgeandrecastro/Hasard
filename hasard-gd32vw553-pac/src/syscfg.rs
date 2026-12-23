#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    cfg0: Cfg0,
    _reserved1: [u8; 0x04],
    extiss0: Extiss0,
    extiss1: Extiss1,
    extiss2: Extiss2,
    extiss3: Extiss3,
    _reserved5: [u8; 0x08],
    cpsctl: Cpsctl,
    _reserved6: [u8; 0x30],
    cfg1: Cfg1,
    _reserved7: [u8; 0x10],
    scfg: Scfg,
    _reserved8: [u8; 0x94],
    timer0cfg: Timer0cfg,
    timer1cfg: Timer1cfg,
    timer2cfg: Timer2cfg,
}
impl RegisterBlock {
    #[doc = "0x00 - < SYSCFG configuration register 0"]
    #[inline(always)]
    pub const fn cfg0(&self) -> &Cfg0 {
        &self.cfg0
    }
    #[doc = "0x08 - < EXTI sources selection register 0"]
    #[inline(always)]
    pub const fn extiss0(&self) -> &Extiss0 {
        &self.extiss0
    }
    #[doc = "0x0c - < EXTI sources selection register 1"]
    #[inline(always)]
    pub const fn extiss1(&self) -> &Extiss1 {
        &self.extiss1
    }
    #[doc = "0x10 - < EXTI sources selection register 2"]
    #[inline(always)]
    pub const fn extiss2(&self) -> &Extiss2 {
        &self.extiss2
    }
    #[doc = "0x14 - < EXTI sources selection register 3"]
    #[inline(always)]
    pub const fn extiss3(&self) -> &Extiss3 {
        &self.extiss3
    }
    #[doc = "0x20 - < I/O compensation control register"]
    #[inline(always)]
    pub const fn cpsctl(&self) -> &Cpsctl {
        &self.cpsctl
    }
    #[doc = "0x54 - < SYSCFG configuration register 1"]
    #[inline(always)]
    pub const fn cfg1(&self) -> &Cfg1 {
        &self.cfg1
    }
    #[doc = "0x68 - < SYSCFG shared SRAM configuration register"]
    #[inline(always)]
    pub const fn scfg(&self) -> &Scfg {
        &self.scfg
    }
    #[doc = "0x100 - < Timer0 controls the register from slave model"]
    #[inline(always)]
    pub const fn timer0cfg(&self) -> &Timer0cfg {
        &self.timer0cfg
    }
    #[doc = "0x104 - < Timer1 controls the register from slave model"]
    #[inline(always)]
    pub const fn timer1cfg(&self) -> &Timer1cfg {
        &self.timer1cfg
    }
    #[doc = "0x108 - < Timer2 controls the register from slave model"]
    #[inline(always)]
    pub const fn timer2cfg(&self) -> &Timer2cfg {
        &self.timer2cfg
    }
}
#[doc = "cfg0 (rw) register accessor: < SYSCFG configuration register 0\n\nYou can [`read`](crate::Reg::read) this register and get [`cfg0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cfg0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cfg0`] module"]
#[doc(alias = "cfg0")]
pub type Cfg0 = crate::Reg<cfg0::Cfg0Spec>;
#[doc = "< SYSCFG configuration register 0"]
pub mod cfg0;
#[doc = "extiss0 (rw) register accessor: < EXTI sources selection register 0\n\nYou can [`read`](crate::Reg::read) this register and get [`extiss0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`extiss0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@extiss0`] module"]
#[doc(alias = "extiss0")]
pub type Extiss0 = crate::Reg<extiss0::Extiss0Spec>;
#[doc = "< EXTI sources selection register 0"]
pub mod extiss0;
#[doc = "extiss1 (rw) register accessor: < EXTI sources selection register 1\n\nYou can [`read`](crate::Reg::read) this register and get [`extiss1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`extiss1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@extiss1`] module"]
#[doc(alias = "extiss1")]
pub type Extiss1 = crate::Reg<extiss1::Extiss1Spec>;
#[doc = "< EXTI sources selection register 1"]
pub mod extiss1;
#[doc = "extiss2 (rw) register accessor: < EXTI sources selection register 2\n\nYou can [`read`](crate::Reg::read) this register and get [`extiss2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`extiss2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@extiss2`] module"]
#[doc(alias = "extiss2")]
pub type Extiss2 = crate::Reg<extiss2::Extiss2Spec>;
#[doc = "< EXTI sources selection register 2"]
pub mod extiss2;
#[doc = "extiss3 (rw) register accessor: < EXTI sources selection register 3\n\nYou can [`read`](crate::Reg::read) this register and get [`extiss3::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`extiss3::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@extiss3`] module"]
#[doc(alias = "extiss3")]
pub type Extiss3 = crate::Reg<extiss3::Extiss3Spec>;
#[doc = "< EXTI sources selection register 3"]
pub mod extiss3;
#[doc = "cpsctl (rw) register accessor: < I/O compensation control register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpsctl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpsctl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cpsctl`] module"]
#[doc(alias = "cpsctl")]
pub type Cpsctl = crate::Reg<cpsctl::CpsctlSpec>;
#[doc = "< I/O compensation control register"]
pub mod cpsctl;
#[doc = "cfg1 (rw) register accessor: < SYSCFG configuration register 1\n\nYou can [`read`](crate::Reg::read) this register and get [`cfg1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cfg1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cfg1`] module"]
#[doc(alias = "cfg1")]
pub type Cfg1 = crate::Reg<cfg1::Cfg1Spec>;
#[doc = "< SYSCFG configuration register 1"]
pub mod cfg1;
#[doc = "scfg (rw) register accessor: < SYSCFG shared SRAM configuration register\n\nYou can [`read`](crate::Reg::read) this register and get [`scfg::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`scfg::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@scfg`] module"]
#[doc(alias = "scfg")]
pub type Scfg = crate::Reg<scfg::ScfgSpec>;
#[doc = "< SYSCFG shared SRAM configuration register"]
pub mod scfg;
#[doc = "timer0cfg (rw) register accessor: < Timer0 controls the register from slave model\n\nYou can [`read`](crate::Reg::read) this register and get [`timer0cfg::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer0cfg::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timer0cfg`] module"]
#[doc(alias = "timer0cfg")]
pub type Timer0cfg = crate::Reg<timer0cfg::Timer0cfgSpec>;
#[doc = "< Timer0 controls the register from slave model"]
pub mod timer0cfg;
#[doc = "timer1cfg (rw) register accessor: < Timer1 controls the register from slave model\n\nYou can [`read`](crate::Reg::read) this register and get [`timer1cfg::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer1cfg::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timer1cfg`] module"]
#[doc(alias = "timer1cfg")]
pub type Timer1cfg = crate::Reg<timer1cfg::Timer1cfgSpec>;
#[doc = "< Timer1 controls the register from slave model"]
pub mod timer1cfg;
#[doc = "timer2cfg (rw) register accessor: < Timer2 controls the register from slave model\n\nYou can [`read`](crate::Reg::read) this register and get [`timer2cfg::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer2cfg::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timer2cfg`] module"]
#[doc(alias = "timer2cfg")]
pub type Timer2cfg = crate::Reg<timer2cfg::Timer2cfgSpec>;
#[doc = "< Timer2 controls the register from slave model"]
pub mod timer2cfg;
