#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    conf0: Conf0,
    int_raw: IntRaw,
    int_st: IntSt,
    int_ena: IntEna,
    int_clr: IntClr,
    conf1: Conf1,
    state0: State0,
    state1: State1,
    escape_conf: EscapeConf,
    hung_conf: HungConf,
    ack_num: AckNum,
    rx_head: RxHead,
    quick_sent: QuickSent,
    reg_q0_word0: RegQ0Word0,
    reg_q0_word1: RegQ0Word1,
    reg_q1_word0: RegQ1Word0,
    reg_q1_word1: RegQ1Word1,
    reg_q2_word0: RegQ2Word0,
    reg_q2_word1: RegQ2Word1,
    reg_q3_word0: RegQ3Word0,
    reg_q3_word1: RegQ3Word1,
    reg_q4_word0: RegQ4Word0,
    reg_q4_word1: RegQ4Word1,
    reg_q5_word0: RegQ5Word0,
    reg_q5_word1: RegQ5Word1,
    reg_q6_word0: RegQ6Word0,
    reg_q6_word1: RegQ6Word1,
    esc_conf0: EscConf0,
    esc_conf1: EscConf1,
    esc_conf2: EscConf2,
    esc_conf3: EscConf3,
    pkt_thres: PktThres,
    date: Date,
}
impl RegisterBlock {
    #[doc = "0x00 - a"]
    #[inline(always)]
    pub const fn conf0(&self) -> &Conf0 {
        &self.conf0
    }
    #[doc = "0x04 - a"]
    #[inline(always)]
    pub const fn int_raw(&self) -> &IntRaw {
        &self.int_raw
    }
    #[doc = "0x08 - a"]
    #[inline(always)]
    pub const fn int_st(&self) -> &IntSt {
        &self.int_st
    }
    #[doc = "0x0c - a"]
    #[inline(always)]
    pub const fn int_ena(&self) -> &IntEna {
        &self.int_ena
    }
    #[doc = "0x10 - a"]
    #[inline(always)]
    pub const fn int_clr(&self) -> &IntClr {
        &self.int_clr
    }
    #[doc = "0x14 - a"]
    #[inline(always)]
    pub const fn conf1(&self) -> &Conf1 {
        &self.conf1
    }
    #[doc = "0x18 - a"]
    #[inline(always)]
    pub const fn state0(&self) -> &State0 {
        &self.state0
    }
    #[doc = "0x1c - a"]
    #[inline(always)]
    pub const fn state1(&self) -> &State1 {
        &self.state1
    }
    #[doc = "0x20 - a"]
    #[inline(always)]
    pub const fn escape_conf(&self) -> &EscapeConf {
        &self.escape_conf
    }
    #[doc = "0x24 - a"]
    #[inline(always)]
    pub const fn hung_conf(&self) -> &HungConf {
        &self.hung_conf
    }
    #[doc = "0x28 - a"]
    #[inline(always)]
    pub const fn ack_num(&self) -> &AckNum {
        &self.ack_num
    }
    #[doc = "0x2c - a"]
    #[inline(always)]
    pub const fn rx_head(&self) -> &RxHead {
        &self.rx_head
    }
    #[doc = "0x30 - a"]
    #[inline(always)]
    pub const fn quick_sent(&self) -> &QuickSent {
        &self.quick_sent
    }
    #[doc = "0x34 - a"]
    #[inline(always)]
    pub const fn reg_q0_word0(&self) -> &RegQ0Word0 {
        &self.reg_q0_word0
    }
    #[doc = "0x38 - a"]
    #[inline(always)]
    pub const fn reg_q0_word1(&self) -> &RegQ0Word1 {
        &self.reg_q0_word1
    }
    #[doc = "0x3c - a"]
    #[inline(always)]
    pub const fn reg_q1_word0(&self) -> &RegQ1Word0 {
        &self.reg_q1_word0
    }
    #[doc = "0x40 - a"]
    #[inline(always)]
    pub const fn reg_q1_word1(&self) -> &RegQ1Word1 {
        &self.reg_q1_word1
    }
    #[doc = "0x44 - a"]
    #[inline(always)]
    pub const fn reg_q2_word0(&self) -> &RegQ2Word0 {
        &self.reg_q2_word0
    }
    #[doc = "0x48 - a"]
    #[inline(always)]
    pub const fn reg_q2_word1(&self) -> &RegQ2Word1 {
        &self.reg_q2_word1
    }
    #[doc = "0x4c - a"]
    #[inline(always)]
    pub const fn reg_q3_word0(&self) -> &RegQ3Word0 {
        &self.reg_q3_word0
    }
    #[doc = "0x50 - a"]
    #[inline(always)]
    pub const fn reg_q3_word1(&self) -> &RegQ3Word1 {
        &self.reg_q3_word1
    }
    #[doc = "0x54 - a"]
    #[inline(always)]
    pub const fn reg_q4_word0(&self) -> &RegQ4Word0 {
        &self.reg_q4_word0
    }
    #[doc = "0x58 - a"]
    #[inline(always)]
    pub const fn reg_q4_word1(&self) -> &RegQ4Word1 {
        &self.reg_q4_word1
    }
    #[doc = "0x5c - a"]
    #[inline(always)]
    pub const fn reg_q5_word0(&self) -> &RegQ5Word0 {
        &self.reg_q5_word0
    }
    #[doc = "0x60 - a"]
    #[inline(always)]
    pub const fn reg_q5_word1(&self) -> &RegQ5Word1 {
        &self.reg_q5_word1
    }
    #[doc = "0x64 - a"]
    #[inline(always)]
    pub const fn reg_q6_word0(&self) -> &RegQ6Word0 {
        &self.reg_q6_word0
    }
    #[doc = "0x68 - a"]
    #[inline(always)]
    pub const fn reg_q6_word1(&self) -> &RegQ6Word1 {
        &self.reg_q6_word1
    }
    #[doc = "0x6c - a"]
    #[inline(always)]
    pub const fn esc_conf0(&self) -> &EscConf0 {
        &self.esc_conf0
    }
    #[doc = "0x70 - a"]
    #[inline(always)]
    pub const fn esc_conf1(&self) -> &EscConf1 {
        &self.esc_conf1
    }
    #[doc = "0x74 - a"]
    #[inline(always)]
    pub const fn esc_conf2(&self) -> &EscConf2 {
        &self.esc_conf2
    }
    #[doc = "0x78 - a"]
    #[inline(always)]
    pub const fn esc_conf3(&self) -> &EscConf3 {
        &self.esc_conf3
    }
    #[doc = "0x7c - a"]
    #[inline(always)]
    pub const fn pkt_thres(&self) -> &PktThres {
        &self.pkt_thres
    }
    #[doc = "0x80 - a"]
    #[inline(always)]
    pub const fn date(&self) -> &Date {
        &self.date
    }
}
#[doc = "CONF0 (rw) register accessor: a\n\nYou can [`read`](crate::Reg::read) this register and get [`conf0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`conf0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@conf0`] module"]
#[doc(alias = "CONF0")]
pub type Conf0 = crate::Reg<conf0::Conf0Spec>;
#[doc = "a"]
pub mod conf0;
#[doc = "INT_RAW (rw) register accessor: a\n\nYou can [`read`](crate::Reg::read) this register and get [`int_raw::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`int_raw::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@int_raw`] module"]
#[doc(alias = "INT_RAW")]
pub type IntRaw = crate::Reg<int_raw::IntRawSpec>;
#[doc = "a"]
pub mod int_raw;
#[doc = "INT_ST (r) register accessor: a\n\nYou can [`read`](crate::Reg::read) this register and get [`int_st::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@int_st`] module"]
#[doc(alias = "INT_ST")]
pub type IntSt = crate::Reg<int_st::IntStSpec>;
#[doc = "a"]
pub mod int_st;
#[doc = "INT_ENA (rw) register accessor: a\n\nYou can [`read`](crate::Reg::read) this register and get [`int_ena::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`int_ena::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@int_ena`] module"]
#[doc(alias = "INT_ENA")]
pub type IntEna = crate::Reg<int_ena::IntEnaSpec>;
#[doc = "a"]
pub mod int_ena;
#[doc = "INT_CLR (w) register accessor: a\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`int_clr::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@int_clr`] module"]
#[doc(alias = "INT_CLR")]
pub type IntClr = crate::Reg<int_clr::IntClrSpec>;
#[doc = "a"]
pub mod int_clr;
#[doc = "CONF1 (rw) register accessor: a\n\nYou can [`read`](crate::Reg::read) this register and get [`conf1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`conf1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@conf1`] module"]
#[doc(alias = "CONF1")]
pub type Conf1 = crate::Reg<conf1::Conf1Spec>;
#[doc = "a"]
pub mod conf1;
#[doc = "STATE0 (r) register accessor: a\n\nYou can [`read`](crate::Reg::read) this register and get [`state0::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@state0`] module"]
#[doc(alias = "STATE0")]
pub type State0 = crate::Reg<state0::State0Spec>;
#[doc = "a"]
pub mod state0;
#[doc = "STATE1 (r) register accessor: a\n\nYou can [`read`](crate::Reg::read) this register and get [`state1::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@state1`] module"]
#[doc(alias = "STATE1")]
pub type State1 = crate::Reg<state1::State1Spec>;
#[doc = "a"]
pub mod state1;
#[doc = "ESCAPE_CONF (rw) register accessor: a\n\nYou can [`read`](crate::Reg::read) this register and get [`escape_conf::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`escape_conf::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@escape_conf`] module"]
#[doc(alias = "ESCAPE_CONF")]
pub type EscapeConf = crate::Reg<escape_conf::EscapeConfSpec>;
#[doc = "a"]
pub mod escape_conf;
#[doc = "HUNG_CONF (rw) register accessor: a\n\nYou can [`read`](crate::Reg::read) this register and get [`hung_conf::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`hung_conf::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@hung_conf`] module"]
#[doc(alias = "HUNG_CONF")]
pub type HungConf = crate::Reg<hung_conf::HungConfSpec>;
#[doc = "a"]
pub mod hung_conf;
#[doc = "ACK_NUM (rw) register accessor: a\n\nYou can [`read`](crate::Reg::read) this register and get [`ack_num::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ack_num::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ack_num`] module"]
#[doc(alias = "ACK_NUM")]
pub type AckNum = crate::Reg<ack_num::AckNumSpec>;
#[doc = "a"]
pub mod ack_num;
#[doc = "RX_HEAD (r) register accessor: a\n\nYou can [`read`](crate::Reg::read) this register and get [`rx_head::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rx_head`] module"]
#[doc(alias = "RX_HEAD")]
pub type RxHead = crate::Reg<rx_head::RxHeadSpec>;
#[doc = "a"]
pub mod rx_head;
#[doc = "QUICK_SENT (rw) register accessor: a\n\nYou can [`read`](crate::Reg::read) this register and get [`quick_sent::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`quick_sent::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@quick_sent`] module"]
#[doc(alias = "QUICK_SENT")]
pub type QuickSent = crate::Reg<quick_sent::QuickSentSpec>;
#[doc = "a"]
pub mod quick_sent;
#[doc = "REG_Q0_WORD0 (rw) register accessor: a\n\nYou can [`read`](crate::Reg::read) this register and get [`reg_q0_word0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`reg_q0_word0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@reg_q0_word0`] module"]
#[doc(alias = "REG_Q0_WORD0")]
pub type RegQ0Word0 = crate::Reg<reg_q0_word0::RegQ0Word0Spec>;
#[doc = "a"]
pub mod reg_q0_word0;
#[doc = "REG_Q0_WORD1 (rw) register accessor: a\n\nYou can [`read`](crate::Reg::read) this register and get [`reg_q0_word1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`reg_q0_word1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@reg_q0_word1`] module"]
#[doc(alias = "REG_Q0_WORD1")]
pub type RegQ0Word1 = crate::Reg<reg_q0_word1::RegQ0Word1Spec>;
#[doc = "a"]
pub mod reg_q0_word1;
#[doc = "REG_Q1_WORD0 (rw) register accessor: a\n\nYou can [`read`](crate::Reg::read) this register and get [`reg_q1_word0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`reg_q1_word0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@reg_q1_word0`] module"]
#[doc(alias = "REG_Q1_WORD0")]
pub type RegQ1Word0 = crate::Reg<reg_q1_word0::RegQ1Word0Spec>;
#[doc = "a"]
pub mod reg_q1_word0;
#[doc = "REG_Q1_WORD1 (rw) register accessor: a\n\nYou can [`read`](crate::Reg::read) this register and get [`reg_q1_word1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`reg_q1_word1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@reg_q1_word1`] module"]
#[doc(alias = "REG_Q1_WORD1")]
pub type RegQ1Word1 = crate::Reg<reg_q1_word1::RegQ1Word1Spec>;
#[doc = "a"]
pub mod reg_q1_word1;
#[doc = "REG_Q2_WORD0 (rw) register accessor: a\n\nYou can [`read`](crate::Reg::read) this register and get [`reg_q2_word0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`reg_q2_word0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@reg_q2_word0`] module"]
#[doc(alias = "REG_Q2_WORD0")]
pub type RegQ2Word0 = crate::Reg<reg_q2_word0::RegQ2Word0Spec>;
#[doc = "a"]
pub mod reg_q2_word0;
#[doc = "REG_Q2_WORD1 (rw) register accessor: a\n\nYou can [`read`](crate::Reg::read) this register and get [`reg_q2_word1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`reg_q2_word1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@reg_q2_word1`] module"]
#[doc(alias = "REG_Q2_WORD1")]
pub type RegQ2Word1 = crate::Reg<reg_q2_word1::RegQ2Word1Spec>;
#[doc = "a"]
pub mod reg_q2_word1;
#[doc = "REG_Q3_WORD0 (rw) register accessor: a\n\nYou can [`read`](crate::Reg::read) this register and get [`reg_q3_word0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`reg_q3_word0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@reg_q3_word0`] module"]
#[doc(alias = "REG_Q3_WORD0")]
pub type RegQ3Word0 = crate::Reg<reg_q3_word0::RegQ3Word0Spec>;
#[doc = "a"]
pub mod reg_q3_word0;
#[doc = "REG_Q3_WORD1 (rw) register accessor: a\n\nYou can [`read`](crate::Reg::read) this register and get [`reg_q3_word1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`reg_q3_word1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@reg_q3_word1`] module"]
#[doc(alias = "REG_Q3_WORD1")]
pub type RegQ3Word1 = crate::Reg<reg_q3_word1::RegQ3Word1Spec>;
#[doc = "a"]
pub mod reg_q3_word1;
#[doc = "REG_Q4_WORD0 (rw) register accessor: a\n\nYou can [`read`](crate::Reg::read) this register and get [`reg_q4_word0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`reg_q4_word0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@reg_q4_word0`] module"]
#[doc(alias = "REG_Q4_WORD0")]
pub type RegQ4Word0 = crate::Reg<reg_q4_word0::RegQ4Word0Spec>;
#[doc = "a"]
pub mod reg_q4_word0;
#[doc = "REG_Q4_WORD1 (rw) register accessor: a\n\nYou can [`read`](crate::Reg::read) this register and get [`reg_q4_word1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`reg_q4_word1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@reg_q4_word1`] module"]
#[doc(alias = "REG_Q4_WORD1")]
pub type RegQ4Word1 = crate::Reg<reg_q4_word1::RegQ4Word1Spec>;
#[doc = "a"]
pub mod reg_q4_word1;
#[doc = "REG_Q5_WORD0 (rw) register accessor: a\n\nYou can [`read`](crate::Reg::read) this register and get [`reg_q5_word0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`reg_q5_word0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@reg_q5_word0`] module"]
#[doc(alias = "REG_Q5_WORD0")]
pub type RegQ5Word0 = crate::Reg<reg_q5_word0::RegQ5Word0Spec>;
#[doc = "a"]
pub mod reg_q5_word0;
#[doc = "REG_Q5_WORD1 (rw) register accessor: a\n\nYou can [`read`](crate::Reg::read) this register and get [`reg_q5_word1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`reg_q5_word1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@reg_q5_word1`] module"]
#[doc(alias = "REG_Q5_WORD1")]
pub type RegQ5Word1 = crate::Reg<reg_q5_word1::RegQ5Word1Spec>;
#[doc = "a"]
pub mod reg_q5_word1;
#[doc = "REG_Q6_WORD0 (rw) register accessor: a\n\nYou can [`read`](crate::Reg::read) this register and get [`reg_q6_word0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`reg_q6_word0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@reg_q6_word0`] module"]
#[doc(alias = "REG_Q6_WORD0")]
pub type RegQ6Word0 = crate::Reg<reg_q6_word0::RegQ6Word0Spec>;
#[doc = "a"]
pub mod reg_q6_word0;
#[doc = "REG_Q6_WORD1 (rw) register accessor: a\n\nYou can [`read`](crate::Reg::read) this register and get [`reg_q6_word1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`reg_q6_word1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@reg_q6_word1`] module"]
#[doc(alias = "REG_Q6_WORD1")]
pub type RegQ6Word1 = crate::Reg<reg_q6_word1::RegQ6Word1Spec>;
#[doc = "a"]
pub mod reg_q6_word1;
#[doc = "ESC_CONF0 (rw) register accessor: a\n\nYou can [`read`](crate::Reg::read) this register and get [`esc_conf0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`esc_conf0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@esc_conf0`] module"]
#[doc(alias = "ESC_CONF0")]
pub type EscConf0 = crate::Reg<esc_conf0::EscConf0Spec>;
#[doc = "a"]
pub mod esc_conf0;
#[doc = "ESC_CONF1 (rw) register accessor: a\n\nYou can [`read`](crate::Reg::read) this register and get [`esc_conf1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`esc_conf1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@esc_conf1`] module"]
#[doc(alias = "ESC_CONF1")]
pub type EscConf1 = crate::Reg<esc_conf1::EscConf1Spec>;
#[doc = "a"]
pub mod esc_conf1;
#[doc = "ESC_CONF2 (rw) register accessor: a\n\nYou can [`read`](crate::Reg::read) this register and get [`esc_conf2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`esc_conf2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@esc_conf2`] module"]
#[doc(alias = "ESC_CONF2")]
pub type EscConf2 = crate::Reg<esc_conf2::EscConf2Spec>;
#[doc = "a"]
pub mod esc_conf2;
#[doc = "ESC_CONF3 (rw) register accessor: a\n\nYou can [`read`](crate::Reg::read) this register and get [`esc_conf3::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`esc_conf3::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@esc_conf3`] module"]
#[doc(alias = "ESC_CONF3")]
pub type EscConf3 = crate::Reg<esc_conf3::EscConf3Spec>;
#[doc = "a"]
pub mod esc_conf3;
#[doc = "PKT_THRES (rw) register accessor: a\n\nYou can [`read`](crate::Reg::read) this register and get [`pkt_thres::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pkt_thres::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pkt_thres`] module"]
#[doc(alias = "PKT_THRES")]
pub type PktThres = crate::Reg<pkt_thres::PktThresSpec>;
#[doc = "a"]
pub mod pkt_thres;
#[doc = "DATE (rw) register accessor: a\n\nYou can [`read`](crate::Reg::read) this register and get [`date::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`date::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@date`] module"]
#[doc(alias = "DATE")]
pub type Date = crate::Reg<date::DateSpec>;
#[doc = "a"]
pub mod date;
