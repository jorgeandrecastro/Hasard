#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    pwm0_ctrl: Pwm0Ctrl,
    pwm0_pwm0_t1: Pwm0Pwm0T1,
    pwm0_pwm0_t2: Pwm0Pwm0T2,
    pwm0_pwm0_t3: Pwm0Pwm0T3,
    pwm0_pwm0_t4: Pwm0Pwm0T4,
    pwm0_pwm1_t1: Pwm0Pwm1T1,
    pwm0_pwm1_t2: Pwm0Pwm1T2,
    pwm0_pwm1_t3: Pwm0Pwm1T3,
    pwm0_pwm1_t4: Pwm0Pwm1T4,
    pwm0_cpu: Pwm0Cpu,
    pwm0_pwm0_rd_data: Pwm0Pwm0RdData,
    pwm0_pwm1_rd_data: Pwm0Pwm1RdData,
    _reserved12: [u8; 0x10],
    pwm1_ctrl: Pwm1Ctrl,
    pwm1_pwm0_t1: Pwm1Pwm0T1,
    pwm1_pwm0_t2: Pwm1Pwm0T2,
    pwm1_pwm0_t3: Pwm1Pwm0T3,
    pwm1_pwm0_t4: Pwm1Pwm0T4,
    pwm1_pwm1_t1: Pwm1Pwm1T1,
    pwm1_pwm1_t2: Pwm1Pwm1T2,
    pwm1_pwm1_t3: Pwm1Pwm1T3,
    pwm1_pwm1_t4: Pwm1Pwm1T4,
    pwm1_cpu: Pwm1Cpu,
    pwm1_pwm0_rd_data: Pwm1Pwm0RdData,
    pwm1_pwm1_rd_data: Pwm1Pwm1RdData,
    _reserved24: [u8; 0x10],
    pwm2_ctrl: Pwm2Ctrl,
    pwm2_pwm0_t1: Pwm2Pwm0T1,
    pwm2_pwm0_t2: Pwm2Pwm0T2,
    pwm2_pwm0_t3: Pwm2Pwm0T3,
    pwm2_pwm0_t4: Pwm2Pwm0T4,
    pwm2_pwm1_t1: Pwm2Pwm1T1,
    pwm2_pwm1_t2: Pwm2Pwm1T2,
    pwm2_pwm1_t3: Pwm2Pwm1T3,
    pwm2_pwm1_t4: Pwm2Pwm1T4,
    pwm2_cpu: Pwm2Cpu,
    pwm2_pwm0_rd_data: Pwm2Pwm0RdData,
    pwm2_pwm1_rd_data: Pwm2Pwm1RdData,
}
impl RegisterBlock {
    #[doc = "0x00 - pwm0_ctrl register"]
    #[inline(always)]
    pub const fn pwm0_ctrl(&self) -> &Pwm0Ctrl {
        &self.pwm0_ctrl
    }
    #[doc = "0x04 - pwm0_pwm0_t1 register"]
    #[inline(always)]
    pub const fn pwm0_pwm0_t1(&self) -> &Pwm0Pwm0T1 {
        &self.pwm0_pwm0_t1
    }
    #[doc = "0x08 - pwm0_pwm0_t2 register"]
    #[inline(always)]
    pub const fn pwm0_pwm0_t2(&self) -> &Pwm0Pwm0T2 {
        &self.pwm0_pwm0_t2
    }
    #[doc = "0x0c - pwm0_pwm0_t3 register"]
    #[inline(always)]
    pub const fn pwm0_pwm0_t3(&self) -> &Pwm0Pwm0T3 {
        &self.pwm0_pwm0_t3
    }
    #[doc = "0x10 - pwm0_pwm0_t4 register"]
    #[inline(always)]
    pub const fn pwm0_pwm0_t4(&self) -> &Pwm0Pwm0T4 {
        &self.pwm0_pwm0_t4
    }
    #[doc = "0x14 - pwm0_pwm1_t1 register"]
    #[inline(always)]
    pub const fn pwm0_pwm1_t1(&self) -> &Pwm0Pwm1T1 {
        &self.pwm0_pwm1_t1
    }
    #[doc = "0x18 - pwm0_pwm1_t2 register"]
    #[inline(always)]
    pub const fn pwm0_pwm1_t2(&self) -> &Pwm0Pwm1T2 {
        &self.pwm0_pwm1_t2
    }
    #[doc = "0x1c - pwm0_pwm1_t3 register"]
    #[inline(always)]
    pub const fn pwm0_pwm1_t3(&self) -> &Pwm0Pwm1T3 {
        &self.pwm0_pwm1_t3
    }
    #[doc = "0x20 - pwm0_pwm1_t4 register"]
    #[inline(always)]
    pub const fn pwm0_pwm1_t4(&self) -> &Pwm0Pwm1T4 {
        &self.pwm0_pwm1_t4
    }
    #[doc = "0x24 - pwm0_cpu register"]
    #[inline(always)]
    pub const fn pwm0_cpu(&self) -> &Pwm0Cpu {
        &self.pwm0_cpu
    }
    #[doc = "0x28 - pwm0_pwm0_rd_data register"]
    #[inline(always)]
    pub const fn pwm0_pwm0_rd_data(&self) -> &Pwm0Pwm0RdData {
        &self.pwm0_pwm0_rd_data
    }
    #[doc = "0x2c - pwm0_pwm1_rd_data register"]
    #[inline(always)]
    pub const fn pwm0_pwm1_rd_data(&self) -> &Pwm0Pwm1RdData {
        &self.pwm0_pwm1_rd_data
    }
    #[doc = "0x40 - pwm1_ctrl register"]
    #[inline(always)]
    pub const fn pwm1_ctrl(&self) -> &Pwm1Ctrl {
        &self.pwm1_ctrl
    }
    #[doc = "0x44 - pwm1_pwm0_t1 register"]
    #[inline(always)]
    pub const fn pwm1_pwm0_t1(&self) -> &Pwm1Pwm0T1 {
        &self.pwm1_pwm0_t1
    }
    #[doc = "0x48 - pwm1_pwm0_t2 register"]
    #[inline(always)]
    pub const fn pwm1_pwm0_t2(&self) -> &Pwm1Pwm0T2 {
        &self.pwm1_pwm0_t2
    }
    #[doc = "0x4c - pwm1_pwm0_t3 register"]
    #[inline(always)]
    pub const fn pwm1_pwm0_t3(&self) -> &Pwm1Pwm0T3 {
        &self.pwm1_pwm0_t3
    }
    #[doc = "0x50 - pwm1_pwm0_t4 register"]
    #[inline(always)]
    pub const fn pwm1_pwm0_t4(&self) -> &Pwm1Pwm0T4 {
        &self.pwm1_pwm0_t4
    }
    #[doc = "0x54 - pwm1_pwm1_t1 register"]
    #[inline(always)]
    pub const fn pwm1_pwm1_t1(&self) -> &Pwm1Pwm1T1 {
        &self.pwm1_pwm1_t1
    }
    #[doc = "0x58 - pwm1_pwm1_t2 register"]
    #[inline(always)]
    pub const fn pwm1_pwm1_t2(&self) -> &Pwm1Pwm1T2 {
        &self.pwm1_pwm1_t2
    }
    #[doc = "0x5c - pwm1_pwm1_t3 register"]
    #[inline(always)]
    pub const fn pwm1_pwm1_t3(&self) -> &Pwm1Pwm1T3 {
        &self.pwm1_pwm1_t3
    }
    #[doc = "0x60 - pwm1_pwm1_t4 register"]
    #[inline(always)]
    pub const fn pwm1_pwm1_t4(&self) -> &Pwm1Pwm1T4 {
        &self.pwm1_pwm1_t4
    }
    #[doc = "0x64 - pwm1_cpu register"]
    #[inline(always)]
    pub const fn pwm1_cpu(&self) -> &Pwm1Cpu {
        &self.pwm1_cpu
    }
    #[doc = "0x68 - pwm1_pwm0_rd_data register"]
    #[inline(always)]
    pub const fn pwm1_pwm0_rd_data(&self) -> &Pwm1Pwm0RdData {
        &self.pwm1_pwm0_rd_data
    }
    #[doc = "0x6c - pwm1_pwm1_rd_data register"]
    #[inline(always)]
    pub const fn pwm1_pwm1_rd_data(&self) -> &Pwm1Pwm1RdData {
        &self.pwm1_pwm1_rd_data
    }
    #[doc = "0x80 - pwm2_ctrl register"]
    #[inline(always)]
    pub const fn pwm2_ctrl(&self) -> &Pwm2Ctrl {
        &self.pwm2_ctrl
    }
    #[doc = "0x84 - pwm2_pwm0_t1 register"]
    #[inline(always)]
    pub const fn pwm2_pwm0_t1(&self) -> &Pwm2Pwm0T1 {
        &self.pwm2_pwm0_t1
    }
    #[doc = "0x88 - pwm2_pwm0_t2 register"]
    #[inline(always)]
    pub const fn pwm2_pwm0_t2(&self) -> &Pwm2Pwm0T2 {
        &self.pwm2_pwm0_t2
    }
    #[doc = "0x8c - pwm2_pwm0_t3 register"]
    #[inline(always)]
    pub const fn pwm2_pwm0_t3(&self) -> &Pwm2Pwm0T3 {
        &self.pwm2_pwm0_t3
    }
    #[doc = "0x90 - pwm2_pwm0_t4 register"]
    #[inline(always)]
    pub const fn pwm2_pwm0_t4(&self) -> &Pwm2Pwm0T4 {
        &self.pwm2_pwm0_t4
    }
    #[doc = "0x94 - pwm2_pwm1_t1 register"]
    #[inline(always)]
    pub const fn pwm2_pwm1_t1(&self) -> &Pwm2Pwm1T1 {
        &self.pwm2_pwm1_t1
    }
    #[doc = "0x98 - pwm2_pwm1_t2 register"]
    #[inline(always)]
    pub const fn pwm2_pwm1_t2(&self) -> &Pwm2Pwm1T2 {
        &self.pwm2_pwm1_t2
    }
    #[doc = "0x9c - pwm2_pwm1_t3 register"]
    #[inline(always)]
    pub const fn pwm2_pwm1_t3(&self) -> &Pwm2Pwm1T3 {
        &self.pwm2_pwm1_t3
    }
    #[doc = "0xa0 - pwm2_pwm1_t4 register"]
    #[inline(always)]
    pub const fn pwm2_pwm1_t4(&self) -> &Pwm2Pwm1T4 {
        &self.pwm2_pwm1_t4
    }
    #[doc = "0xa4 - pwm2_cpu register"]
    #[inline(always)]
    pub const fn pwm2_cpu(&self) -> &Pwm2Cpu {
        &self.pwm2_cpu
    }
    #[doc = "0xa8 - pwm2_pwm0_rd_data register"]
    #[inline(always)]
    pub const fn pwm2_pwm0_rd_data(&self) -> &Pwm2Pwm0RdData {
        &self.pwm2_pwm0_rd_data
    }
    #[doc = "0xac - pwm2_pwm1_rd_data register"]
    #[inline(always)]
    pub const fn pwm2_pwm1_rd_data(&self) -> &Pwm2Pwm1RdData {
        &self.pwm2_pwm1_rd_data
    }
}
#[doc = "pwm0_ctrl (rw) register accessor: pwm0_ctrl register\n\nYou can [`read`](crate::Reg::read) this register and get [`pwm0_ctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwm0_ctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pwm0_ctrl`] module"]
#[doc(alias = "pwm0_ctrl")]
pub type Pwm0Ctrl = crate::Reg<pwm0_ctrl::Pwm0CtrlSpec>;
#[doc = "pwm0_ctrl register"]
pub mod pwm0_ctrl;
#[doc = "pwm0_pwm0_t1 (rw) register accessor: pwm0_pwm0_t1 register\n\nYou can [`read`](crate::Reg::read) this register and get [`pwm0_pwm0_t1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwm0_pwm0_t1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pwm0_pwm0_t1`] module"]
#[doc(alias = "pwm0_pwm0_t1")]
pub type Pwm0Pwm0T1 = crate::Reg<pwm0_pwm0_t1::Pwm0Pwm0T1Spec>;
#[doc = "pwm0_pwm0_t1 register"]
pub mod pwm0_pwm0_t1;
#[doc = "pwm0_pwm0_t2 (rw) register accessor: pwm0_pwm0_t2 register\n\nYou can [`read`](crate::Reg::read) this register and get [`pwm0_pwm0_t2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwm0_pwm0_t2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pwm0_pwm0_t2`] module"]
#[doc(alias = "pwm0_pwm0_t2")]
pub type Pwm0Pwm0T2 = crate::Reg<pwm0_pwm0_t2::Pwm0Pwm0T2Spec>;
#[doc = "pwm0_pwm0_t2 register"]
pub mod pwm0_pwm0_t2;
#[doc = "pwm0_pwm0_t3 (rw) register accessor: pwm0_pwm0_t3 register\n\nYou can [`read`](crate::Reg::read) this register and get [`pwm0_pwm0_t3::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwm0_pwm0_t3::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pwm0_pwm0_t3`] module"]
#[doc(alias = "pwm0_pwm0_t3")]
pub type Pwm0Pwm0T3 = crate::Reg<pwm0_pwm0_t3::Pwm0Pwm0T3Spec>;
#[doc = "pwm0_pwm0_t3 register"]
pub mod pwm0_pwm0_t3;
#[doc = "pwm0_pwm0_t4 (rw) register accessor: pwm0_pwm0_t4 register\n\nYou can [`read`](crate::Reg::read) this register and get [`pwm0_pwm0_t4::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwm0_pwm0_t4::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pwm0_pwm0_t4`] module"]
#[doc(alias = "pwm0_pwm0_t4")]
pub type Pwm0Pwm0T4 = crate::Reg<pwm0_pwm0_t4::Pwm0Pwm0T4Spec>;
#[doc = "pwm0_pwm0_t4 register"]
pub mod pwm0_pwm0_t4;
#[doc = "pwm0_pwm1_t1 (rw) register accessor: pwm0_pwm1_t1 register\n\nYou can [`read`](crate::Reg::read) this register and get [`pwm0_pwm1_t1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwm0_pwm1_t1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pwm0_pwm1_t1`] module"]
#[doc(alias = "pwm0_pwm1_t1")]
pub type Pwm0Pwm1T1 = crate::Reg<pwm0_pwm1_t1::Pwm0Pwm1T1Spec>;
#[doc = "pwm0_pwm1_t1 register"]
pub mod pwm0_pwm1_t1;
#[doc = "pwm0_pwm1_t2 (rw) register accessor: pwm0_pwm1_t2 register\n\nYou can [`read`](crate::Reg::read) this register and get [`pwm0_pwm1_t2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwm0_pwm1_t2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pwm0_pwm1_t2`] module"]
#[doc(alias = "pwm0_pwm1_t2")]
pub type Pwm0Pwm1T2 = crate::Reg<pwm0_pwm1_t2::Pwm0Pwm1T2Spec>;
#[doc = "pwm0_pwm1_t2 register"]
pub mod pwm0_pwm1_t2;
#[doc = "pwm0_pwm1_t3 (rw) register accessor: pwm0_pwm1_t3 register\n\nYou can [`read`](crate::Reg::read) this register and get [`pwm0_pwm1_t3::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwm0_pwm1_t3::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pwm0_pwm1_t3`] module"]
#[doc(alias = "pwm0_pwm1_t3")]
pub type Pwm0Pwm1T3 = crate::Reg<pwm0_pwm1_t3::Pwm0Pwm1T3Spec>;
#[doc = "pwm0_pwm1_t3 register"]
pub mod pwm0_pwm1_t3;
#[doc = "pwm0_pwm1_t4 (rw) register accessor: pwm0_pwm1_t4 register\n\nYou can [`read`](crate::Reg::read) this register and get [`pwm0_pwm1_t4::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwm0_pwm1_t4::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pwm0_pwm1_t4`] module"]
#[doc(alias = "pwm0_pwm1_t4")]
pub type Pwm0Pwm1T4 = crate::Reg<pwm0_pwm1_t4::Pwm0Pwm1T4Spec>;
#[doc = "pwm0_pwm1_t4 register"]
pub mod pwm0_pwm1_t4;
#[doc = "pwm0_cpu (rw) register accessor: pwm0_cpu register\n\nYou can [`read`](crate::Reg::read) this register and get [`pwm0_cpu::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwm0_cpu::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pwm0_cpu`] module"]
#[doc(alias = "pwm0_cpu")]
pub type Pwm0Cpu = crate::Reg<pwm0_cpu::Pwm0CpuSpec>;
#[doc = "pwm0_cpu register"]
pub mod pwm0_cpu;
#[doc = "pwm0_pwm0_rd_data (rw) register accessor: pwm0_pwm0_rd_data register\n\nYou can [`read`](crate::Reg::read) this register and get [`pwm0_pwm0_rd_data::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwm0_pwm0_rd_data::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pwm0_pwm0_rd_data`] module"]
#[doc(alias = "pwm0_pwm0_rd_data")]
pub type Pwm0Pwm0RdData = crate::Reg<pwm0_pwm0_rd_data::Pwm0Pwm0RdDataSpec>;
#[doc = "pwm0_pwm0_rd_data register"]
pub mod pwm0_pwm0_rd_data;
#[doc = "pwm0_pwm1_rd_data (rw) register accessor: pwm0_pwm1_rd_data register\n\nYou can [`read`](crate::Reg::read) this register and get [`pwm0_pwm1_rd_data::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwm0_pwm1_rd_data::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pwm0_pwm1_rd_data`] module"]
#[doc(alias = "pwm0_pwm1_rd_data")]
pub type Pwm0Pwm1RdData = crate::Reg<pwm0_pwm1_rd_data::Pwm0Pwm1RdDataSpec>;
#[doc = "pwm0_pwm1_rd_data register"]
pub mod pwm0_pwm1_rd_data;
#[doc = "pwm1_ctrl (rw) register accessor: pwm1_ctrl register\n\nYou can [`read`](crate::Reg::read) this register and get [`pwm1_ctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwm1_ctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pwm1_ctrl`] module"]
#[doc(alias = "pwm1_ctrl")]
pub type Pwm1Ctrl = crate::Reg<pwm1_ctrl::Pwm1CtrlSpec>;
#[doc = "pwm1_ctrl register"]
pub mod pwm1_ctrl;
#[doc = "pwm1_pwm0_t1 (rw) register accessor: pwm1_pwm0_t1 register\n\nYou can [`read`](crate::Reg::read) this register and get [`pwm1_pwm0_t1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwm1_pwm0_t1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pwm1_pwm0_t1`] module"]
#[doc(alias = "pwm1_pwm0_t1")]
pub type Pwm1Pwm0T1 = crate::Reg<pwm1_pwm0_t1::Pwm1Pwm0T1Spec>;
#[doc = "pwm1_pwm0_t1 register"]
pub mod pwm1_pwm0_t1;
#[doc = "pwm1_pwm0_t2 (rw) register accessor: pwm1_pwm0_t2 register\n\nYou can [`read`](crate::Reg::read) this register and get [`pwm1_pwm0_t2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwm1_pwm0_t2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pwm1_pwm0_t2`] module"]
#[doc(alias = "pwm1_pwm0_t2")]
pub type Pwm1Pwm0T2 = crate::Reg<pwm1_pwm0_t2::Pwm1Pwm0T2Spec>;
#[doc = "pwm1_pwm0_t2 register"]
pub mod pwm1_pwm0_t2;
#[doc = "pwm1_pwm0_t3 (rw) register accessor: pwm1_pwm0_t3 register\n\nYou can [`read`](crate::Reg::read) this register and get [`pwm1_pwm0_t3::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwm1_pwm0_t3::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pwm1_pwm0_t3`] module"]
#[doc(alias = "pwm1_pwm0_t3")]
pub type Pwm1Pwm0T3 = crate::Reg<pwm1_pwm0_t3::Pwm1Pwm0T3Spec>;
#[doc = "pwm1_pwm0_t3 register"]
pub mod pwm1_pwm0_t3;
#[doc = "pwm1_pwm0_t4 (rw) register accessor: pwm1_pwm0_t4 register\n\nYou can [`read`](crate::Reg::read) this register and get [`pwm1_pwm0_t4::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwm1_pwm0_t4::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pwm1_pwm0_t4`] module"]
#[doc(alias = "pwm1_pwm0_t4")]
pub type Pwm1Pwm0T4 = crate::Reg<pwm1_pwm0_t4::Pwm1Pwm0T4Spec>;
#[doc = "pwm1_pwm0_t4 register"]
pub mod pwm1_pwm0_t4;
#[doc = "pwm1_pwm1_t1 (rw) register accessor: pwm1_pwm1_t1 register\n\nYou can [`read`](crate::Reg::read) this register and get [`pwm1_pwm1_t1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwm1_pwm1_t1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pwm1_pwm1_t1`] module"]
#[doc(alias = "pwm1_pwm1_t1")]
pub type Pwm1Pwm1T1 = crate::Reg<pwm1_pwm1_t1::Pwm1Pwm1T1Spec>;
#[doc = "pwm1_pwm1_t1 register"]
pub mod pwm1_pwm1_t1;
#[doc = "pwm1_pwm1_t2 (rw) register accessor: pwm1_pwm1_t2 register\n\nYou can [`read`](crate::Reg::read) this register and get [`pwm1_pwm1_t2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwm1_pwm1_t2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pwm1_pwm1_t2`] module"]
#[doc(alias = "pwm1_pwm1_t2")]
pub type Pwm1Pwm1T2 = crate::Reg<pwm1_pwm1_t2::Pwm1Pwm1T2Spec>;
#[doc = "pwm1_pwm1_t2 register"]
pub mod pwm1_pwm1_t2;
#[doc = "pwm1_pwm1_t3 (rw) register accessor: pwm1_pwm1_t3 register\n\nYou can [`read`](crate::Reg::read) this register and get [`pwm1_pwm1_t3::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwm1_pwm1_t3::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pwm1_pwm1_t3`] module"]
#[doc(alias = "pwm1_pwm1_t3")]
pub type Pwm1Pwm1T3 = crate::Reg<pwm1_pwm1_t3::Pwm1Pwm1T3Spec>;
#[doc = "pwm1_pwm1_t3 register"]
pub mod pwm1_pwm1_t3;
#[doc = "pwm1_pwm1_t4 (rw) register accessor: pwm1_pwm1_t4 register\n\nYou can [`read`](crate::Reg::read) this register and get [`pwm1_pwm1_t4::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwm1_pwm1_t4::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pwm1_pwm1_t4`] module"]
#[doc(alias = "pwm1_pwm1_t4")]
pub type Pwm1Pwm1T4 = crate::Reg<pwm1_pwm1_t4::Pwm1Pwm1T4Spec>;
#[doc = "pwm1_pwm1_t4 register"]
pub mod pwm1_pwm1_t4;
#[doc = "pwm1_cpu (rw) register accessor: pwm1_cpu register\n\nYou can [`read`](crate::Reg::read) this register and get [`pwm1_cpu::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwm1_cpu::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pwm1_cpu`] module"]
#[doc(alias = "pwm1_cpu")]
pub type Pwm1Cpu = crate::Reg<pwm1_cpu::Pwm1CpuSpec>;
#[doc = "pwm1_cpu register"]
pub mod pwm1_cpu;
#[doc = "pwm1_pwm0_rd_data (rw) register accessor: pwm1_pwm0_rd_data register\n\nYou can [`read`](crate::Reg::read) this register and get [`pwm1_pwm0_rd_data::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwm1_pwm0_rd_data::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pwm1_pwm0_rd_data`] module"]
#[doc(alias = "pwm1_pwm0_rd_data")]
pub type Pwm1Pwm0RdData = crate::Reg<pwm1_pwm0_rd_data::Pwm1Pwm0RdDataSpec>;
#[doc = "pwm1_pwm0_rd_data register"]
pub mod pwm1_pwm0_rd_data;
#[doc = "pwm1_pwm1_rd_data (rw) register accessor: pwm1_pwm1_rd_data register\n\nYou can [`read`](crate::Reg::read) this register and get [`pwm1_pwm1_rd_data::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwm1_pwm1_rd_data::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pwm1_pwm1_rd_data`] module"]
#[doc(alias = "pwm1_pwm1_rd_data")]
pub type Pwm1Pwm1RdData = crate::Reg<pwm1_pwm1_rd_data::Pwm1Pwm1RdDataSpec>;
#[doc = "pwm1_pwm1_rd_data register"]
pub mod pwm1_pwm1_rd_data;
#[doc = "pwm2_ctrl (rw) register accessor: pwm2_ctrl register\n\nYou can [`read`](crate::Reg::read) this register and get [`pwm2_ctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwm2_ctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pwm2_ctrl`] module"]
#[doc(alias = "pwm2_ctrl")]
pub type Pwm2Ctrl = crate::Reg<pwm2_ctrl::Pwm2CtrlSpec>;
#[doc = "pwm2_ctrl register"]
pub mod pwm2_ctrl;
#[doc = "pwm2_pwm0_t1 (rw) register accessor: pwm2_pwm0_t1 register\n\nYou can [`read`](crate::Reg::read) this register and get [`pwm2_pwm0_t1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwm2_pwm0_t1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pwm2_pwm0_t1`] module"]
#[doc(alias = "pwm2_pwm0_t1")]
pub type Pwm2Pwm0T1 = crate::Reg<pwm2_pwm0_t1::Pwm2Pwm0T1Spec>;
#[doc = "pwm2_pwm0_t1 register"]
pub mod pwm2_pwm0_t1;
#[doc = "pwm2_pwm0_t2 (rw) register accessor: pwm2_pwm0_t2 register\n\nYou can [`read`](crate::Reg::read) this register and get [`pwm2_pwm0_t2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwm2_pwm0_t2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pwm2_pwm0_t2`] module"]
#[doc(alias = "pwm2_pwm0_t2")]
pub type Pwm2Pwm0T2 = crate::Reg<pwm2_pwm0_t2::Pwm2Pwm0T2Spec>;
#[doc = "pwm2_pwm0_t2 register"]
pub mod pwm2_pwm0_t2;
#[doc = "pwm2_pwm0_t3 (rw) register accessor: pwm2_pwm0_t3 register\n\nYou can [`read`](crate::Reg::read) this register and get [`pwm2_pwm0_t3::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwm2_pwm0_t3::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pwm2_pwm0_t3`] module"]
#[doc(alias = "pwm2_pwm0_t3")]
pub type Pwm2Pwm0T3 = crate::Reg<pwm2_pwm0_t3::Pwm2Pwm0T3Spec>;
#[doc = "pwm2_pwm0_t3 register"]
pub mod pwm2_pwm0_t3;
#[doc = "pwm2_pwm0_t4 (rw) register accessor: pwm2_pwm0_t4 register\n\nYou can [`read`](crate::Reg::read) this register and get [`pwm2_pwm0_t4::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwm2_pwm0_t4::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pwm2_pwm0_t4`] module"]
#[doc(alias = "pwm2_pwm0_t4")]
pub type Pwm2Pwm0T4 = crate::Reg<pwm2_pwm0_t4::Pwm2Pwm0T4Spec>;
#[doc = "pwm2_pwm0_t4 register"]
pub mod pwm2_pwm0_t4;
#[doc = "pwm2_pwm1_t1 (rw) register accessor: pwm2_pwm1_t1 register\n\nYou can [`read`](crate::Reg::read) this register and get [`pwm2_pwm1_t1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwm2_pwm1_t1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pwm2_pwm1_t1`] module"]
#[doc(alias = "pwm2_pwm1_t1")]
pub type Pwm2Pwm1T1 = crate::Reg<pwm2_pwm1_t1::Pwm2Pwm1T1Spec>;
#[doc = "pwm2_pwm1_t1 register"]
pub mod pwm2_pwm1_t1;
#[doc = "pwm2_pwm1_t2 (rw) register accessor: pwm2_pwm1_t2 register\n\nYou can [`read`](crate::Reg::read) this register and get [`pwm2_pwm1_t2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwm2_pwm1_t2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pwm2_pwm1_t2`] module"]
#[doc(alias = "pwm2_pwm1_t2")]
pub type Pwm2Pwm1T2 = crate::Reg<pwm2_pwm1_t2::Pwm2Pwm1T2Spec>;
#[doc = "pwm2_pwm1_t2 register"]
pub mod pwm2_pwm1_t2;
#[doc = "pwm2_pwm1_t3 (rw) register accessor: pwm2_pwm1_t3 register\n\nYou can [`read`](crate::Reg::read) this register and get [`pwm2_pwm1_t3::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwm2_pwm1_t3::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pwm2_pwm1_t3`] module"]
#[doc(alias = "pwm2_pwm1_t3")]
pub type Pwm2Pwm1T3 = crate::Reg<pwm2_pwm1_t3::Pwm2Pwm1T3Spec>;
#[doc = "pwm2_pwm1_t3 register"]
pub mod pwm2_pwm1_t3;
#[doc = "pwm2_pwm1_t4 (rw) register accessor: pwm2_pwm1_t4 register\n\nYou can [`read`](crate::Reg::read) this register and get [`pwm2_pwm1_t4::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwm2_pwm1_t4::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pwm2_pwm1_t4`] module"]
#[doc(alias = "pwm2_pwm1_t4")]
pub type Pwm2Pwm1T4 = crate::Reg<pwm2_pwm1_t4::Pwm2Pwm1T4Spec>;
#[doc = "pwm2_pwm1_t4 register"]
pub mod pwm2_pwm1_t4;
#[doc = "pwm2_cpu (rw) register accessor: pwm2_cpu register\n\nYou can [`read`](crate::Reg::read) this register and get [`pwm2_cpu::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwm2_cpu::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pwm2_cpu`] module"]
#[doc(alias = "pwm2_cpu")]
pub type Pwm2Cpu = crate::Reg<pwm2_cpu::Pwm2CpuSpec>;
#[doc = "pwm2_cpu register"]
pub mod pwm2_cpu;
#[doc = "pwm2_pwm0_rd_data (rw) register accessor: pwm2_pwm0_rd_data register\n\nYou can [`read`](crate::Reg::read) this register and get [`pwm2_pwm0_rd_data::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwm2_pwm0_rd_data::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pwm2_pwm0_rd_data`] module"]
#[doc(alias = "pwm2_pwm0_rd_data")]
pub type Pwm2Pwm0RdData = crate::Reg<pwm2_pwm0_rd_data::Pwm2Pwm0RdDataSpec>;
#[doc = "pwm2_pwm0_rd_data register"]
pub mod pwm2_pwm0_rd_data;
#[doc = "pwm2_pwm1_rd_data (rw) register accessor: pwm2_pwm1_rd_data register\n\nYou can [`read`](crate::Reg::read) this register and get [`pwm2_pwm1_rd_data::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwm2_pwm1_rd_data::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pwm2_pwm1_rd_data`] module"]
#[doc(alias = "pwm2_pwm1_rd_data")]
pub type Pwm2Pwm1RdData = crate::Reg<pwm2_pwm1_rd_data::Pwm2Pwm1RdDataSpec>;
#[doc = "pwm2_pwm1_rd_data register"]
pub mod pwm2_pwm1_rd_data;
