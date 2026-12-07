#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    transmit_config: TransmitConfig,
    transmit_interrupt: TransmitInterrupt,
    transmit_data: [TransmitData; 2],
    transmit_width: TransmitWidth,
    _reserved4: [u8; 0x2c],
    irrx_config: IrrxConfig,
    irrx_int_sts: IrrxIntSts,
    irrx_pw_config: IrrxPwConfig,
    _reserved7: [u8; 0x04],
    irrx_data_count: IrrxDataCount,
    irrx_data_word0: IrrxDataWord0,
    irrx_data_word1: IrrxDataWord1,
    _reserved10: [u8; 0x24],
    receive_config: ReceiveConfig,
    receive_interrupt: ReceiveInterrupt,
    receive_width: ReceiveWidth,
    ir_fifo_rdata: IrFifoRdata,
    receive_bit_count: ReceiveBitCount,
    receive_data: [ReceiveData; 2],
}
impl RegisterBlock {
    #[doc = "0x00 - ??"]
    #[inline(always)]
    pub const fn transmit_config(&self) -> &TransmitConfig {
        &self.transmit_config
    }
    #[doc = "0x04 - ??"]
    #[inline(always)]
    pub const fn transmit_interrupt(&self) -> &TransmitInterrupt {
        &self.transmit_interrupt
    }
    #[doc = "0x08..0x10 - ??"]
    #[inline(always)]
    pub const fn transmit_data(&self, n: usize) -> &TransmitData {
        &self.transmit_data[n]
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x08..0x10 - ??"]
    #[inline(always)]
    pub fn transmit_data_iter(&self) -> impl Iterator<Item = &TransmitData> {
        self.transmit_data.iter()
    }
    #[doc = "0x10 - ??"]
    #[inline(always)]
    pub const fn transmit_width(&self) -> &TransmitWidth {
        &self.transmit_width
    }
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
    #[doc = "0x80 - ??"]
    #[inline(always)]
    pub const fn receive_config(&self) -> &ReceiveConfig {
        &self.receive_config
    }
    #[doc = "0x84 - ??"]
    #[inline(always)]
    pub const fn receive_interrupt(&self) -> &ReceiveInterrupt {
        &self.receive_interrupt
    }
    #[doc = "0x88 - ??"]
    #[inline(always)]
    pub const fn receive_width(&self) -> &ReceiveWidth {
        &self.receive_width
    }
    #[doc = "0x8c - ir_fifo_rdata (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn ir_fifo_rdata(&self) -> &IrFifoRdata {
        &self.ir_fifo_rdata
    }
    #[doc = "0x90 - ??"]
    #[inline(always)]
    pub const fn receive_bit_count(&self) -> &ReceiveBitCount {
        &self.receive_bit_count
    }
    #[doc = "0x94..0x9c - ??"]
    #[inline(always)]
    pub const fn receive_data(&self, n: usize) -> &ReceiveData {
        &self.receive_data[n]
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x94..0x9c - ??"]
    #[inline(always)]
    pub fn receive_data_iter(&self) -> impl Iterator<Item = &ReceiveData> {
        self.receive_data.iter()
    }
}
#[doc = "transmit_config (rw) register accessor: ??\n\nYou can [`read`](crate::Reg::read) this register and get [`transmit_config::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`transmit_config::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@transmit_config`] module"]
#[doc(alias = "transmit_config")]
pub type TransmitConfig = crate::Reg<transmit_config::TransmitConfigSpec>;
#[doc = "??"]
pub mod transmit_config;
#[doc = "transmit_interrupt (rw) register accessor: ??\n\nYou can [`read`](crate::Reg::read) this register and get [`transmit_interrupt::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`transmit_interrupt::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@transmit_interrupt`] module"]
#[doc(alias = "transmit_interrupt")]
pub type TransmitInterrupt = crate::Reg<transmit_interrupt::TransmitInterruptSpec>;
#[doc = "??"]
pub mod transmit_interrupt;
#[doc = "transmit_data (rw) register accessor: ??\n\nYou can [`read`](crate::Reg::read) this register and get [`transmit_data::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`transmit_data::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@transmit_data`] module"]
#[doc(alias = "transmit_data")]
pub type TransmitData = crate::Reg<transmit_data::TransmitDataSpec>;
#[doc = "??"]
pub mod transmit_data;
#[doc = "transmit_width (rw) register accessor: ??\n\nYou can [`read`](crate::Reg::read) this register and get [`transmit_width::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`transmit_width::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@transmit_width`] module"]
#[doc(alias = "transmit_width")]
pub type TransmitWidth = crate::Reg<transmit_width::TransmitWidthSpec>;
#[doc = "??"]
pub mod transmit_width;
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
#[doc = "irrx_data_count (rw) register accessor: irrx_data_count (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`irrx_data_count::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`irrx_data_count::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@irrx_data_count`] module"]
#[doc(alias = "irrx_data_count")]
pub type IrrxDataCount = crate::Reg<irrx_data_count::IrrxDataCountSpec>;
#[doc = "irrx_data_count (from bouffalo_sdk lhal)"]
pub mod irrx_data_count;
#[doc = "irrx_data_word0 (rw) register accessor: irrx_data_word0 (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`irrx_data_word0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`irrx_data_word0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@irrx_data_word0`] module"]
#[doc(alias = "irrx_data_word0")]
pub type IrrxDataWord0 = crate::Reg<irrx_data_word0::IrrxDataWord0Spec>;
#[doc = "irrx_data_word0 (from bouffalo_sdk lhal)"]
pub mod irrx_data_word0;
#[doc = "irrx_data_word1 (rw) register accessor: irrx_data_word1 (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`irrx_data_word1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`irrx_data_word1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@irrx_data_word1`] module"]
#[doc(alias = "irrx_data_word1")]
pub type IrrxDataWord1 = crate::Reg<irrx_data_word1::IrrxDataWord1Spec>;
#[doc = "irrx_data_word1 (from bouffalo_sdk lhal)"]
pub mod irrx_data_word1;
#[doc = "receive_config (rw) register accessor: ??\n\nYou can [`read`](crate::Reg::read) this register and get [`receive_config::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`receive_config::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@receive_config`] module"]
#[doc(alias = "receive_config")]
pub type ReceiveConfig = crate::Reg<receive_config::ReceiveConfigSpec>;
#[doc = "??"]
pub mod receive_config;
#[doc = "receive_interrupt (rw) register accessor: ??\n\nYou can [`read`](crate::Reg::read) this register and get [`receive_interrupt::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`receive_interrupt::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@receive_interrupt`] module"]
#[doc(alias = "receive_interrupt")]
pub type ReceiveInterrupt = crate::Reg<receive_interrupt::ReceiveInterruptSpec>;
#[doc = "??"]
pub mod receive_interrupt;
#[doc = "receive_width (rw) register accessor: ??\n\nYou can [`read`](crate::Reg::read) this register and get [`receive_width::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`receive_width::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@receive_width`] module"]
#[doc(alias = "receive_width")]
pub type ReceiveWidth = crate::Reg<receive_width::ReceiveWidthSpec>;
#[doc = "??"]
pub mod receive_width;
#[doc = "ir_fifo_rdata (rw) register accessor: ir_fifo_rdata (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`ir_fifo_rdata::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ir_fifo_rdata::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ir_fifo_rdata`] module"]
#[doc(alias = "ir_fifo_rdata")]
pub type IrFifoRdata = crate::Reg<ir_fifo_rdata::IrFifoRdataSpec>;
#[doc = "ir_fifo_rdata (from bouffalo_sdk lhal)"]
pub mod ir_fifo_rdata;
#[doc = "receive_bit_count (rw) register accessor: ??\n\nYou can [`read`](crate::Reg::read) this register and get [`receive_bit_count::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`receive_bit_count::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@receive_bit_count`] module"]
#[doc(alias = "receive_bit_count")]
pub type ReceiveBitCount = crate::Reg<receive_bit_count::ReceiveBitCountSpec>;
#[doc = "??"]
pub mod receive_bit_count;
#[doc = "receive_data (rw) register accessor: ??\n\nYou can [`read`](crate::Reg::read) this register and get [`receive_data::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`receive_data::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@receive_data`] module"]
#[doc(alias = "receive_data")]
pub type ReceiveData = crate::Reg<receive_data::ReceiveDataSpec>;
#[doc = "??"]
pub mod receive_data;
