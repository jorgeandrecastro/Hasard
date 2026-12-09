#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    _reserved0: [u8; 0x40],
    irrx_config: IrrxConfig,
    irrx_int_sts: IrrxIntSts,
    irrx_pw_config: IrrxPwConfig,
    _reserved3: [u8; 0x04],
    irrx_data_count: IrrxDataCount,
    irrx_data_word0: IrrxDataWord0,
    irrx_data_word1: IrrxDataWord1,
    _reserved6: [u8; 0x24],
    ir_fifo_config_0: IrFifoConfig0,
    ir_fifo_config_1: IrFifoConfig1,
    _reserved8: [u8; 0x04],
    ir_fifo_rdata: IrFifoRdata,
}
impl RegisterBlock {
    #[doc = "0x40 - irrx_config (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn irrx_config(&self) -> &IrrxConfig {
        &self.irrx_config
    }
    #[doc = "0x44 - irrx_int_sts (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn irrx_int_sts(&self) -> &IrrxIntSts {
        &self.irrx_int_sts
    }
    #[doc = "0x48 - irrx_pw_config (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn irrx_pw_config(&self) -> &IrrxPwConfig {
        &self.irrx_pw_config
    }
    #[doc = "0x50 - irrx_data_count (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn irrx_data_count(&self) -> &IrrxDataCount {
        &self.irrx_data_count
    }
    #[doc = "0x54 - irrx_data_word0 (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn irrx_data_word0(&self) -> &IrrxDataWord0 {
        &self.irrx_data_word0
    }
    #[doc = "0x58 - irrx_data_word1 (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn irrx_data_word1(&self) -> &IrrxDataWord1 {
        &self.irrx_data_word1
    }
    #[doc = "0x80 - ir_fifo_config_0 (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn ir_fifo_config_0(&self) -> &IrFifoConfig0 {
        &self.ir_fifo_config_0
    }
    #[doc = "0x84 - ir_fifo_config_1 (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn ir_fifo_config_1(&self) -> &IrFifoConfig1 {
        &self.ir_fifo_config_1
    }
    #[doc = "0x8c - ir_fifo_rdata (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn ir_fifo_rdata(&self) -> &IrFifoRdata {
        &self.ir_fifo_rdata
    }
}
#[doc = "irrx_config (rw) register accessor: irrx_config (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`irrx_config::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`irrx_config::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@irrx_config`] module"]
#[doc(alias = "irrx_config")]
pub type IrrxConfig = crate::Reg<irrx_config::IrrxConfigSpec>;
#[doc = "irrx_config (from bouffalo_sdk lhal)"]
pub mod irrx_config;
#[doc = "irrx_int_sts (rw) register accessor: irrx_int_sts (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`irrx_int_sts::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`irrx_int_sts::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@irrx_int_sts`] module"]
#[doc(alias = "irrx_int_sts")]
pub type IrrxIntSts = crate::Reg<irrx_int_sts::IrrxIntStsSpec>;
#[doc = "irrx_int_sts (from bouffalo_sdk lhal)"]
pub mod irrx_int_sts;
#[doc = "irrx_pw_config (rw) register accessor: irrx_pw_config (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`irrx_pw_config::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`irrx_pw_config::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@irrx_pw_config`] module"]
#[doc(alias = "irrx_pw_config")]
pub type IrrxPwConfig = crate::Reg<irrx_pw_config::IrrxPwConfigSpec>;
#[doc = "irrx_pw_config (from bouffalo_sdk lhal)"]
pub mod irrx_pw_config;
#[doc = "irrx_data_count (r) register accessor: irrx_data_count (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`irrx_data_count::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@irrx_data_count`] module"]
#[doc(alias = "irrx_data_count")]
pub type IrrxDataCount = crate::Reg<irrx_data_count::IrrxDataCountSpec>;
#[doc = "irrx_data_count (from bouffalo_sdk lhal)"]
pub mod irrx_data_count;
#[doc = "irrx_data_word0 (r) register accessor: irrx_data_word0 (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`irrx_data_word0::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@irrx_data_word0`] module"]
#[doc(alias = "irrx_data_word0")]
pub type IrrxDataWord0 = crate::Reg<irrx_data_word0::IrrxDataWord0Spec>;
#[doc = "irrx_data_word0 (from bouffalo_sdk lhal)"]
pub mod irrx_data_word0;
#[doc = "irrx_data_word1 (r) register accessor: irrx_data_word1 (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`irrx_data_word1::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@irrx_data_word1`] module"]
#[doc(alias = "irrx_data_word1")]
pub type IrrxDataWord1 = crate::Reg<irrx_data_word1::IrrxDataWord1Spec>;
#[doc = "irrx_data_word1 (from bouffalo_sdk lhal)"]
pub mod irrx_data_word1;
#[doc = "ir_fifo_config_0 (rw) register accessor: ir_fifo_config_0 (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`ir_fifo_config_0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ir_fifo_config_0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ir_fifo_config_0`] module"]
#[doc(alias = "ir_fifo_config_0")]
pub type IrFifoConfig0 = crate::Reg<ir_fifo_config_0::IrFifoConfig0Spec>;
#[doc = "ir_fifo_config_0 (from bouffalo_sdk lhal)"]
pub mod ir_fifo_config_0;
#[doc = "ir_fifo_config_1 (rw) register accessor: ir_fifo_config_1 (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`ir_fifo_config_1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ir_fifo_config_1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ir_fifo_config_1`] module"]
#[doc(alias = "ir_fifo_config_1")]
pub type IrFifoConfig1 = crate::Reg<ir_fifo_config_1::IrFifoConfig1Spec>;
#[doc = "ir_fifo_config_1 (from bouffalo_sdk lhal)"]
pub mod ir_fifo_config_1;
#[doc = "ir_fifo_rdata (r) register accessor: ir_fifo_rdata (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`ir_fifo_rdata::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ir_fifo_rdata`] module"]
#[doc(alias = "ir_fifo_rdata")]
pub type IrFifoRdata = crate::Reg<ir_fifo_rdata::IrFifoRdataSpec>;
#[doc = "ir_fifo_rdata (from bouffalo_sdk lhal)"]
pub mod ir_fifo_rdata;
