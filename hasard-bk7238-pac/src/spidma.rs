#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    reg0: Reg0,
    reg1: Reg1,
    _reserved2: [u8; 0x04],
    reg3_rxfifo: Reg3Rxfifo,
    reg4_txfifo: Reg4Txfifo,
    reg5_sta: Reg5Sta,
}
impl RegisterBlock {
    #[doc = "0x00 - reg0 register"]
    #[inline(always)]
    pub const fn reg0(&self) -> &Reg0 {
        &self.reg0
    }
    #[doc = "0x04 - reg1 register"]
    #[inline(always)]
    pub const fn reg1(&self) -> &Reg1 {
        &self.reg1
    }
    #[doc = "0x0c - reg3_rxfifo register"]
    #[inline(always)]
    pub const fn reg3_rxfifo(&self) -> &Reg3Rxfifo {
        &self.reg3_rxfifo
    }
    #[doc = "0x10 - reg4_txfifo register"]
    #[inline(always)]
    pub const fn reg4_txfifo(&self) -> &Reg4Txfifo {
        &self.reg4_txfifo
    }
    #[doc = "0x14 - reg5_sta register"]
    #[inline(always)]
    pub const fn reg5_sta(&self) -> &Reg5Sta {
        &self.reg5_sta
    }
}
#[doc = "reg0 (rw) register accessor: reg0 register\n\nYou can [`read`](crate::Reg::read) this register and get [`reg0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`reg0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@reg0`] module"]
#[doc(alias = "reg0")]
pub type Reg0 = crate::Reg<reg0::Reg0Spec>;
#[doc = "reg0 register"]
pub mod reg0;
#[doc = "reg1 (rw) register accessor: reg1 register\n\nYou can [`read`](crate::Reg::read) this register and get [`reg1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`reg1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@reg1`] module"]
#[doc(alias = "reg1")]
pub type Reg1 = crate::Reg<reg1::Reg1Spec>;
#[doc = "reg1 register"]
pub mod reg1;
#[doc = "reg3_rxfifo (rw) register accessor: reg3_rxfifo register\n\nYou can [`read`](crate::Reg::read) this register and get [`reg3_rxfifo::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`reg3_rxfifo::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@reg3_rxfifo`] module"]
#[doc(alias = "reg3_rxfifo")]
pub type Reg3Rxfifo = crate::Reg<reg3_rxfifo::Reg3RxfifoSpec>;
#[doc = "reg3_rxfifo register"]
pub mod reg3_rxfifo;
#[doc = "reg4_txfifo (rw) register accessor: reg4_txfifo register\n\nYou can [`read`](crate::Reg::read) this register and get [`reg4_txfifo::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`reg4_txfifo::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@reg4_txfifo`] module"]
#[doc(alias = "reg4_txfifo")]
pub type Reg4Txfifo = crate::Reg<reg4_txfifo::Reg4TxfifoSpec>;
#[doc = "reg4_txfifo register"]
pub mod reg4_txfifo;
#[doc = "reg5_sta (rw) register accessor: reg5_sta register\n\nYou can [`read`](crate::Reg::read) this register and get [`reg5_sta::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`reg5_sta::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@reg5_sta`] module"]
#[doc(alias = "reg5_sta")]
pub type Reg5Sta = crate::Reg<reg5_sta::Reg5StaSpec>;
#[doc = "reg5_sta register"]
pub mod reg5_sta;
