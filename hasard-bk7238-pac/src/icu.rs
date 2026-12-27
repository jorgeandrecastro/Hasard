#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    peri_clk_mux: PeriClkMux,
    pwm_clk_mux: PwmClkMux,
    peri_clk_pwd: PeriClkPwd,
    peri_clk_gating: PeriClkGating,
    tl410_clk_pwd: Tl410ClkPwd,
    clk26m_div_factor: Clk26mDivFactor,
    jtag_select: JtagSelect,
    _reserved7: [u8; 0x24],
    interrupt_enable: InterruptEnable,
    global_int_en: GlobalIntEn,
    int_raw_status: IntRawStatus,
    int_status: IntStatus,
    arm_wakeup_en: ArmWakeupEn,
    _reserved12: [u8; 0x2c],
    tl4_int_en: Tl4IntEn,
    tl4_int_raw_status: Tl4IntRawStatus,
    tl4_int_status: Tl4IntStatus,
    tl4_wakeup_en: Tl4WakeupEn,
}
impl RegisterBlock {
    #[doc = "0x00 - peri_clk_mux register"]
    #[inline(always)]
    pub const fn peri_clk_mux(&self) -> &PeriClkMux {
        &self.peri_clk_mux
    }
    #[doc = "0x04 - pwm_clk_mux register"]
    #[inline(always)]
    pub const fn pwm_clk_mux(&self) -> &PwmClkMux {
        &self.pwm_clk_mux
    }
    #[doc = "0x08 - peri_clk_pwd register"]
    #[inline(always)]
    pub const fn peri_clk_pwd(&self) -> &PeriClkPwd {
        &self.peri_clk_pwd
    }
    #[doc = "0x0c - peri_clk_gating register"]
    #[inline(always)]
    pub const fn peri_clk_gating(&self) -> &PeriClkGating {
        &self.peri_clk_gating
    }
    #[doc = "0x10 - tl410_clk_pwd register"]
    #[inline(always)]
    pub const fn tl410_clk_pwd(&self) -> &Tl410ClkPwd {
        &self.tl410_clk_pwd
    }
    #[doc = "0x14 - clk26m_div_factor register"]
    #[inline(always)]
    pub const fn clk26m_div_factor(&self) -> &Clk26mDivFactor {
        &self.clk26m_div_factor
    }
    #[doc = "0x18 - jtag_select register"]
    #[inline(always)]
    pub const fn jtag_select(&self) -> &JtagSelect {
        &self.jtag_select
    }
    #[doc = "0x40 - interrupt_enable register"]
    #[inline(always)]
    pub const fn interrupt_enable(&self) -> &InterruptEnable {
        &self.interrupt_enable
    }
    #[doc = "0x44 - global_int_en register"]
    #[inline(always)]
    pub const fn global_int_en(&self) -> &GlobalIntEn {
        &self.global_int_en
    }
    #[doc = "0x48 - int_raw_status register"]
    #[inline(always)]
    pub const fn int_raw_status(&self) -> &IntRawStatus {
        &self.int_raw_status
    }
    #[doc = "0x4c - int_status register"]
    #[inline(always)]
    pub const fn int_status(&self) -> &IntStatus {
        &self.int_status
    }
    #[doc = "0x50 - arm_wakeup_en register"]
    #[inline(always)]
    pub const fn arm_wakeup_en(&self) -> &ArmWakeupEn {
        &self.arm_wakeup_en
    }
    #[doc = "0x80 - tl4_int_en register"]
    #[inline(always)]
    pub const fn tl4_int_en(&self) -> &Tl4IntEn {
        &self.tl4_int_en
    }
    #[doc = "0x84 - tl4_int_raw_status register"]
    #[inline(always)]
    pub const fn tl4_int_raw_status(&self) -> &Tl4IntRawStatus {
        &self.tl4_int_raw_status
    }
    #[doc = "0x88 - tl4_int_status register"]
    #[inline(always)]
    pub const fn tl4_int_status(&self) -> &Tl4IntStatus {
        &self.tl4_int_status
    }
    #[doc = "0x8c - tl4_wakeup_en register"]
    #[inline(always)]
    pub const fn tl4_wakeup_en(&self) -> &Tl4WakeupEn {
        &self.tl4_wakeup_en
    }
}
#[doc = "peri_clk_mux (rw) register accessor: peri_clk_mux register\n\nYou can [`read`](crate::Reg::read) this register and get [`peri_clk_mux::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`peri_clk_mux::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@peri_clk_mux`] module"]
#[doc(alias = "peri_clk_mux")]
pub type PeriClkMux = crate::Reg<peri_clk_mux::PeriClkMuxSpec>;
#[doc = "peri_clk_mux register"]
pub mod peri_clk_mux;
#[doc = "pwm_clk_mux (rw) register accessor: pwm_clk_mux register\n\nYou can [`read`](crate::Reg::read) this register and get [`pwm_clk_mux::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwm_clk_mux::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pwm_clk_mux`] module"]
#[doc(alias = "pwm_clk_mux")]
pub type PwmClkMux = crate::Reg<pwm_clk_mux::PwmClkMuxSpec>;
#[doc = "pwm_clk_mux register"]
pub mod pwm_clk_mux;
#[doc = "peri_clk_pwd (rw) register accessor: peri_clk_pwd register\n\nYou can [`read`](crate::Reg::read) this register and get [`peri_clk_pwd::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`peri_clk_pwd::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@peri_clk_pwd`] module"]
#[doc(alias = "peri_clk_pwd")]
pub type PeriClkPwd = crate::Reg<peri_clk_pwd::PeriClkPwdSpec>;
#[doc = "peri_clk_pwd register"]
pub mod peri_clk_pwd;
#[doc = "peri_clk_gating (rw) register accessor: peri_clk_gating register\n\nYou can [`read`](crate::Reg::read) this register and get [`peri_clk_gating::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`peri_clk_gating::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@peri_clk_gating`] module"]
#[doc(alias = "peri_clk_gating")]
pub type PeriClkGating = crate::Reg<peri_clk_gating::PeriClkGatingSpec>;
#[doc = "peri_clk_gating register"]
pub mod peri_clk_gating;
#[doc = "tl410_clk_pwd (rw) register accessor: tl410_clk_pwd register\n\nYou can [`read`](crate::Reg::read) this register and get [`tl410_clk_pwd::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tl410_clk_pwd::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tl410_clk_pwd`] module"]
#[doc(alias = "tl410_clk_pwd")]
pub type Tl410ClkPwd = crate::Reg<tl410_clk_pwd::Tl410ClkPwdSpec>;
#[doc = "tl410_clk_pwd register"]
pub mod tl410_clk_pwd;
#[doc = "clk26m_div_factor (rw) register accessor: clk26m_div_factor register\n\nYou can [`read`](crate::Reg::read) this register and get [`clk26m_div_factor::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`clk26m_div_factor::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@clk26m_div_factor`] module"]
#[doc(alias = "clk26m_div_factor")]
pub type Clk26mDivFactor = crate::Reg<clk26m_div_factor::Clk26mDivFactorSpec>;
#[doc = "clk26m_div_factor register"]
pub mod clk26m_div_factor;
#[doc = "jtag_select (rw) register accessor: jtag_select register\n\nYou can [`read`](crate::Reg::read) this register and get [`jtag_select::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`jtag_select::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@jtag_select`] module"]
#[doc(alias = "jtag_select")]
pub type JtagSelect = crate::Reg<jtag_select::JtagSelectSpec>;
#[doc = "jtag_select register"]
pub mod jtag_select;
#[doc = "interrupt_enable (rw) register accessor: interrupt_enable register\n\nYou can [`read`](crate::Reg::read) this register and get [`interrupt_enable::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`interrupt_enable::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@interrupt_enable`] module"]
#[doc(alias = "interrupt_enable")]
pub type InterruptEnable = crate::Reg<interrupt_enable::InterruptEnableSpec>;
#[doc = "interrupt_enable register"]
pub mod interrupt_enable;
#[doc = "global_int_en (rw) register accessor: global_int_en register\n\nYou can [`read`](crate::Reg::read) this register and get [`global_int_en::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`global_int_en::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@global_int_en`] module"]
#[doc(alias = "global_int_en")]
pub type GlobalIntEn = crate::Reg<global_int_en::GlobalIntEnSpec>;
#[doc = "global_int_en register"]
pub mod global_int_en;
#[doc = "int_raw_status (rw) register accessor: int_raw_status register\n\nYou can [`read`](crate::Reg::read) this register and get [`int_raw_status::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`int_raw_status::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@int_raw_status`] module"]
#[doc(alias = "int_raw_status")]
pub type IntRawStatus = crate::Reg<int_raw_status::IntRawStatusSpec>;
#[doc = "int_raw_status register"]
pub mod int_raw_status;
#[doc = "int_status (rw) register accessor: int_status register\n\nYou can [`read`](crate::Reg::read) this register and get [`int_status::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`int_status::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@int_status`] module"]
#[doc(alias = "int_status")]
pub type IntStatus = crate::Reg<int_status::IntStatusSpec>;
#[doc = "int_status register"]
pub mod int_status;
#[doc = "arm_wakeup_en (rw) register accessor: arm_wakeup_en register\n\nYou can [`read`](crate::Reg::read) this register and get [`arm_wakeup_en::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`arm_wakeup_en::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@arm_wakeup_en`] module"]
#[doc(alias = "arm_wakeup_en")]
pub type ArmWakeupEn = crate::Reg<arm_wakeup_en::ArmWakeupEnSpec>;
#[doc = "arm_wakeup_en register"]
pub mod arm_wakeup_en;
#[doc = "tl4_int_en (rw) register accessor: tl4_int_en register\n\nYou can [`read`](crate::Reg::read) this register and get [`tl4_int_en::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tl4_int_en::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tl4_int_en`] module"]
#[doc(alias = "tl4_int_en")]
pub type Tl4IntEn = crate::Reg<tl4_int_en::Tl4IntEnSpec>;
#[doc = "tl4_int_en register"]
pub mod tl4_int_en;
#[doc = "tl4_int_raw_status (rw) register accessor: tl4_int_raw_status register\n\nYou can [`read`](crate::Reg::read) this register and get [`tl4_int_raw_status::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tl4_int_raw_status::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tl4_int_raw_status`] module"]
#[doc(alias = "tl4_int_raw_status")]
pub type Tl4IntRawStatus = crate::Reg<tl4_int_raw_status::Tl4IntRawStatusSpec>;
#[doc = "tl4_int_raw_status register"]
pub mod tl4_int_raw_status;
#[doc = "tl4_int_status (rw) register accessor: tl4_int_status register\n\nYou can [`read`](crate::Reg::read) this register and get [`tl4_int_status::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tl4_int_status::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tl4_int_status`] module"]
#[doc(alias = "tl4_int_status")]
pub type Tl4IntStatus = crate::Reg<tl4_int_status::Tl4IntStatusSpec>;
#[doc = "tl4_int_status register"]
pub mod tl4_int_status;
#[doc = "tl4_wakeup_en (rw) register accessor: tl4_wakeup_en register\n\nYou can [`read`](crate::Reg::read) this register and get [`tl4_wakeup_en::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tl4_wakeup_en::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tl4_wakeup_en`] module"]
#[doc(alias = "tl4_wakeup_en")]
pub type Tl4WakeupEn = crate::Reg<tl4_wakeup_en::Tl4WakeupEnSpec>;
#[doc = "tl4_wakeup_en register"]
pub mod tl4_wakeup_en;
