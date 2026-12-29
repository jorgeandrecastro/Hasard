#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    _reserved0: [u8; 0x40],
    set_start: SetStart,
    set_para_purpose: SetParaPurpose,
    set_para_key: SetParaKey,
    set_para_finish: SetParaFinish,
    set_message_one: SetMessageOne,
    set_message_ing: SetMessageIng,
    set_message_end: SetMessageEnd,
    set_result_finish: SetResultFinish,
    set_invalidate_jtag: SetInvalidateJtag,
    set_invalidate_ds: SetInvalidateDs,
    query_error: QueryError,
    query_busy: QueryBusy,
    _reserved12: [u8; 0x10],
    wr_message_mem: [WrMessageMem; 16],
    rd_result_mem: [RdResultMem; 8],
    _reserved14: [u8; 0x10],
    set_message_pad: SetMessagePad,
    one_block: OneBlock,
    soft_jtag_ctrl: SoftJtagCtrl,
    wr_jtag: WrJtag,
}
impl RegisterBlock {
    #[doc = "0x40 - Process control register 0."]
    #[inline(always)]
    pub const fn set_start(&self) -> &SetStart {
        &self.set_start
    }
    #[doc = "0x44 - Configure purpose."]
    #[inline(always)]
    pub const fn set_para_purpose(&self) -> &SetParaPurpose {
        &self.set_para_purpose
    }
    #[doc = "0x48 - Configure key."]
    #[inline(always)]
    pub const fn set_para_key(&self) -> &SetParaKey {
        &self.set_para_key
    }
    #[doc = "0x4c - Finish initial configuration."]
    #[inline(always)]
    pub const fn set_para_finish(&self) -> &SetParaFinish {
        &self.set_para_finish
    }
    #[doc = "0x50 - Process control register 1."]
    #[inline(always)]
    pub const fn set_message_one(&self) -> &SetMessageOne {
        &self.set_message_one
    }
    #[doc = "0x54 - Process control register 2."]
    #[inline(always)]
    pub const fn set_message_ing(&self) -> &SetMessageIng {
        &self.set_message_ing
    }
    #[doc = "0x58 - Process control register 3."]
    #[inline(always)]
    pub const fn set_message_end(&self) -> &SetMessageEnd {
        &self.set_message_end
    }
    #[doc = "0x5c - Process control register 4."]
    #[inline(always)]
    pub const fn set_result_finish(&self) -> &SetResultFinish {
        &self.set_result_finish
    }
    #[doc = "0x60 - Invalidate register 0."]
    #[inline(always)]
    pub const fn set_invalidate_jtag(&self) -> &SetInvalidateJtag {
        &self.set_invalidate_jtag
    }
    #[doc = "0x64 - Invalidate register 1."]
    #[inline(always)]
    pub const fn set_invalidate_ds(&self) -> &SetInvalidateDs {
        &self.set_invalidate_ds
    }
    #[doc = "0x68 - Error register."]
    #[inline(always)]
    pub const fn query_error(&self) -> &QueryError {
        &self.query_error
    }
    #[doc = "0x6c - Busy register."]
    #[inline(always)]
    pub const fn query_busy(&self) -> &QueryBusy {
        &self.query_busy
    }
    #[doc = "0x80..0xc0 - Message block memory."]
    #[inline(always)]
    pub const fn wr_message_mem(&self, n: usize) -> &WrMessageMem {
        &self.wr_message_mem[n]
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x80..0xc0 - Message block memory."]
    #[inline(always)]
    pub fn wr_message_mem_iter(&self) -> impl Iterator<Item = &WrMessageMem> {
        self.wr_message_mem.iter()
    }
    #[doc = "0xc0..0xe0 - Result from upstream."]
    #[inline(always)]
    pub const fn rd_result_mem(&self, n: usize) -> &RdResultMem {
        &self.rd_result_mem[n]
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0xc0..0xe0 - Result from upstream."]
    #[inline(always)]
    pub fn rd_result_mem_iter(&self) -> impl Iterator<Item = &RdResultMem> {
        self.rd_result_mem.iter()
    }
    #[doc = "0xf0 - Process control register 5."]
    #[inline(always)]
    pub const fn set_message_pad(&self) -> &SetMessagePad {
        &self.set_message_pad
    }
    #[doc = "0xf4 - Process control register 6."]
    #[inline(always)]
    pub const fn one_block(&self) -> &OneBlock {
        &self.one_block
    }
    #[doc = "0xf8 - Jtag register 0."]
    #[inline(always)]
    pub const fn soft_jtag_ctrl(&self) -> &SoftJtagCtrl {
        &self.soft_jtag_ctrl
    }
    #[doc = "0xfc - Jtag register 1."]
    #[inline(always)]
    pub const fn wr_jtag(&self) -> &WrJtag {
        &self.wr_jtag
    }
}
#[doc = "SET_START (w) register accessor: Process control register 0.\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`set_start::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@set_start`] module"]
#[doc(alias = "SET_START")]
pub type SetStart = crate::Reg<set_start::SetStartSpec>;
#[doc = "Process control register 0."]
pub mod set_start;
#[doc = "SET_PARA_PURPOSE (w) register accessor: Configure purpose.\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`set_para_purpose::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@set_para_purpose`] module"]
#[doc(alias = "SET_PARA_PURPOSE")]
pub type SetParaPurpose = crate::Reg<set_para_purpose::SetParaPurposeSpec>;
#[doc = "Configure purpose."]
pub mod set_para_purpose;
#[doc = "SET_PARA_KEY (w) register accessor: Configure key.\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`set_para_key::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@set_para_key`] module"]
#[doc(alias = "SET_PARA_KEY")]
pub type SetParaKey = crate::Reg<set_para_key::SetParaKeySpec>;
#[doc = "Configure key."]
pub mod set_para_key;
#[doc = "SET_PARA_FINISH (w) register accessor: Finish initial configuration.\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`set_para_finish::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@set_para_finish`] module"]
#[doc(alias = "SET_PARA_FINISH")]
pub type SetParaFinish = crate::Reg<set_para_finish::SetParaFinishSpec>;
#[doc = "Finish initial configuration."]
pub mod set_para_finish;
#[doc = "SET_MESSAGE_ONE (w) register accessor: Process control register 1.\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`set_message_one::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@set_message_one`] module"]
#[doc(alias = "SET_MESSAGE_ONE")]
pub type SetMessageOne = crate::Reg<set_message_one::SetMessageOneSpec>;
#[doc = "Process control register 1."]
pub mod set_message_one;
#[doc = "SET_MESSAGE_ING (w) register accessor: Process control register 2.\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`set_message_ing::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@set_message_ing`] module"]
#[doc(alias = "SET_MESSAGE_ING")]
pub type SetMessageIng = crate::Reg<set_message_ing::SetMessageIngSpec>;
#[doc = "Process control register 2."]
pub mod set_message_ing;
#[doc = "SET_MESSAGE_END (w) register accessor: Process control register 3.\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`set_message_end::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@set_message_end`] module"]
#[doc(alias = "SET_MESSAGE_END")]
pub type SetMessageEnd = crate::Reg<set_message_end::SetMessageEndSpec>;
#[doc = "Process control register 3."]
pub mod set_message_end;
#[doc = "SET_RESULT_FINISH (w) register accessor: Process control register 4.\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`set_result_finish::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@set_result_finish`] module"]
#[doc(alias = "SET_RESULT_FINISH")]
pub type SetResultFinish = crate::Reg<set_result_finish::SetResultFinishSpec>;
#[doc = "Process control register 4."]
pub mod set_result_finish;
#[doc = "SET_INVALIDATE_JTAG (w) register accessor: Invalidate register 0.\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`set_invalidate_jtag::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@set_invalidate_jtag`] module"]
#[doc(alias = "SET_INVALIDATE_JTAG")]
pub type SetInvalidateJtag = crate::Reg<set_invalidate_jtag::SetInvalidateJtagSpec>;
#[doc = "Invalidate register 0."]
pub mod set_invalidate_jtag;
#[doc = "SET_INVALIDATE_DS (w) register accessor: Invalidate register 1.\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`set_invalidate_ds::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@set_invalidate_ds`] module"]
#[doc(alias = "SET_INVALIDATE_DS")]
pub type SetInvalidateDs = crate::Reg<set_invalidate_ds::SetInvalidateDsSpec>;
#[doc = "Invalidate register 1."]
pub mod set_invalidate_ds;
#[doc = "QUERY_ERROR (r) register accessor: Error register.\n\nYou can [`read`](crate::Reg::read) this register and get [`query_error::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@query_error`] module"]
#[doc(alias = "QUERY_ERROR")]
pub type QueryError = crate::Reg<query_error::QueryErrorSpec>;
#[doc = "Error register."]
pub mod query_error;
#[doc = "QUERY_BUSY (r) register accessor: Busy register.\n\nYou can [`read`](crate::Reg::read) this register and get [`query_busy::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@query_busy`] module"]
#[doc(alias = "QUERY_BUSY")]
pub type QueryBusy = crate::Reg<query_busy::QueryBusySpec>;
#[doc = "Busy register."]
pub mod query_busy;
#[doc = "WR_MESSAGE_MEM (rw) register accessor: Message block memory.\n\nYou can [`read`](crate::Reg::read) this register and get [`wr_message_mem::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wr_message_mem::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wr_message_mem`] module"]
#[doc(alias = "WR_MESSAGE_MEM")]
pub type WrMessageMem = crate::Reg<wr_message_mem::WrMessageMemSpec>;
#[doc = "Message block memory."]
pub mod wr_message_mem;
#[doc = "RD_RESULT_MEM (rw) register accessor: Result from upstream.\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_result_mem::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rd_result_mem::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rd_result_mem`] module"]
#[doc(alias = "RD_RESULT_MEM")]
pub type RdResultMem = crate::Reg<rd_result_mem::RdResultMemSpec>;
#[doc = "Result from upstream."]
pub mod rd_result_mem;
#[doc = "SET_MESSAGE_PAD (w) register accessor: Process control register 5.\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`set_message_pad::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@set_message_pad`] module"]
#[doc(alias = "SET_MESSAGE_PAD")]
pub type SetMessagePad = crate::Reg<set_message_pad::SetMessagePadSpec>;
#[doc = "Process control register 5."]
pub mod set_message_pad;
#[doc = "ONE_BLOCK (w) register accessor: Process control register 6.\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`one_block::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@one_block`] module"]
#[doc(alias = "ONE_BLOCK")]
pub type OneBlock = crate::Reg<one_block::OneBlockSpec>;
#[doc = "Process control register 6."]
pub mod one_block;
#[doc = "SOFT_JTAG_CTRL (w) register accessor: Jtag register 0.\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`soft_jtag_ctrl::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@soft_jtag_ctrl`] module"]
#[doc(alias = "SOFT_JTAG_CTRL")]
pub type SoftJtagCtrl = crate::Reg<soft_jtag_ctrl::SoftJtagCtrlSpec>;
#[doc = "Jtag register 0."]
pub mod soft_jtag_ctrl;
#[doc = "WR_JTAG (w) register accessor: Jtag register 1.\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wr_jtag::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wr_jtag`] module"]
#[doc(alias = "WR_JTAG")]
pub type WrJtag = crate::Reg<wr_jtag::WrJtagSpec>;
#[doc = "Jtag register 1."]
pub mod wr_jtag;
