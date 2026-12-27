#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    irda_ctrl: IrdaCtrl,
    irda_int_mask: IrdaIntMask,
    irda_int: IrdaInt,
    rx_fifo_dout: RxFifoDout,
}
impl RegisterBlock {
    #[doc = "0x00 - irda_ctrl register"]
    #[inline(always)]
    pub const fn irda_ctrl(&self) -> &IrdaCtrl {
        &self.irda_ctrl
    }
    #[doc = "0x04 - irda_int_mask register"]
    #[inline(always)]
    pub const fn irda_int_mask(&self) -> &IrdaIntMask {
        &self.irda_int_mask
    }
    #[doc = "0x08 - irda_int register"]
    #[inline(always)]
    pub const fn irda_int(&self) -> &IrdaInt {
        &self.irda_int
    }
    #[doc = "0x0c - rx_fifo_dout register"]
    #[inline(always)]
    pub const fn rx_fifo_dout(&self) -> &RxFifoDout {
        &self.rx_fifo_dout
    }
}
#[doc = "irda_ctrl (rw) register accessor: irda_ctrl register\n\nYou can [`read`](crate::Reg::read) this register and get [`irda_ctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`irda_ctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@irda_ctrl`] module"]
#[doc(alias = "irda_ctrl")]
pub type IrdaCtrl = crate::Reg<irda_ctrl::IrdaCtrlSpec>;
#[doc = "irda_ctrl register"]
pub mod irda_ctrl;
#[doc = "irda_int_mask (rw) register accessor: irda_int_mask register\n\nYou can [`read`](crate::Reg::read) this register and get [`irda_int_mask::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`irda_int_mask::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@irda_int_mask`] module"]
#[doc(alias = "irda_int_mask")]
pub type IrdaIntMask = crate::Reg<irda_int_mask::IrdaIntMaskSpec>;
#[doc = "irda_int_mask register"]
pub mod irda_int_mask;
#[doc = "irda_int (rw) register accessor: irda_int register\n\nYou can [`read`](crate::Reg::read) this register and get [`irda_int::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`irda_int::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@irda_int`] module"]
#[doc(alias = "irda_int")]
pub type IrdaInt = crate::Reg<irda_int::IrdaIntSpec>;
#[doc = "irda_int register"]
pub mod irda_int;
#[doc = "rx_fifo_dout (rw) register accessor: rx_fifo_dout register\n\nYou can [`read`](crate::Reg::read) this register and get [`rx_fifo_dout::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rx_fifo_dout::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rx_fifo_dout`] module"]
#[doc(alias = "rx_fifo_dout")]
pub type RxFifoDout = crate::Reg<rx_fifo_dout::RxFifoDoutSpec>;
#[doc = "rx_fifo_dout register"]
pub mod rx_fifo_dout;
