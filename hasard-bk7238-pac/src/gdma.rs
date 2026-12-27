#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    dma0_reg0_conf: Dma0Reg0Conf,
    dma0_reg1_dst_start_addr: Dma0Reg1DstStartAddr,
    dma0_reg2_src_start_addr: Dma0Reg2SrcStartAddr,
    dma0_reg3_dstloop_end_addr: Dma0Reg3DstloopEndAddr,
    dma0_reg4_dstloop_start_addr: Dma0Reg4DstloopStartAddr,
    dma0_reg5_srcloop_end_addr: Dma0Reg5SrcloopEndAddr,
    dma0_reg6_srcloop_start_addr: Dma0Reg6SrcloopStartAddr,
    dma0_reg7_mux_reqs: Dma0Reg7MuxReqs,
    dma1_reg8_conf: Dma1Reg8Conf,
    dma1_reg9_dst_start_addr: Dma1Reg9DstStartAddr,
    dma1_rega_src_start_addr: Dma1RegaSrcStartAddr,
    dma1_regb_dstloop_end_addr: Dma1RegbDstloopEndAddr,
    dma1_regc_dstloop_start_addr: Dma1RegcDstloopStartAddr,
    dma1_regd_srcloop_end_addr: Dma1RegdSrcloopEndAddr,
    dma1_rege_srcloop_start_addr: Dma1RegeSrcloopStartAddr,
    dma1_regf_mux_reqs: Dma1RegfMuxReqs,
    dma2_reg10_conf: Dma2Reg10Conf,
    dma2_reg11_dst_start_addr: Dma2Reg11DstStartAddr,
    dma2_reg12_src_start_addr: Dma2Reg12SrcStartAddr,
    dma2_reg13_dstloop_end_addr: Dma2Reg13DstloopEndAddr,
    dma2_reg14_dstloop_start_addr: Dma2Reg14DstloopStartAddr,
    dma2_reg15_srcloop_end_addr: Dma2Reg15SrcloopEndAddr,
    dma2_reg16_srcloop_start_addr: Dma2Reg16SrcloopStartAddr,
    dma2_reg17_mux_reqs: Dma2Reg17MuxReqs,
    dma3_reg18_conf: Dma3Reg18Conf,
    dma3_reg19_dst_start_addr: Dma3Reg19DstStartAddr,
    dma3_reg1a_src_start_addr: Dma3Reg1aSrcStartAddr,
    dma3_reg1b_dstloop_end_addr: Dma3Reg1bDstloopEndAddr,
    dma3_reg1c_dstloop_start_addr: Dma3Reg1cDstloopStartAddr,
    dma3_reg1d_srcloop_end_addr: Dma3Reg1dSrcloopEndAddr,
    dma3_reg1e_srcloop_start_addr: Dma3Reg1eSrcloopStartAddr,
    dma3_reg1f_mux_reqs: Dma3Reg1fMuxReqs,
    dma4_reg20_conf: Dma4Reg20Conf,
    dma4_reg21_dst_start_addr: Dma4Reg21DstStartAddr,
    dma4_reg22_src_start_addr: Dma4Reg22SrcStartAddr,
    dma4_reg23_dstloop_end_addr: Dma4Reg23DstloopEndAddr,
    dma4_reg24_dstloop_start_addr: Dma4Reg24DstloopStartAddr,
    dma4_reg25_srcloop_end_addr: Dma4Reg25SrcloopEndAddr,
    dma4_reg26_srcloop_start_addr: Dma4Reg26SrcloopStartAddr,
    dma4_reg27_mux_reqs: Dma4Reg27MuxReqs,
    dma5_reg28_conf: Dma5Reg28Conf,
    dma5_reg29_dst_start_addr: Dma5Reg29DstStartAddr,
    dma5_reg2a_src_start_addr: Dma5Reg2aSrcStartAddr,
    dma5_reg2b_dstloop_end_addr: Dma5Reg2bDstloopEndAddr,
    dma5_reg2c_dstloop_start_addr: Dma5Reg2cDstloopStartAddr,
    dma5_reg2d_srcloop_end_addr: Dma5Reg2dSrcloopEndAddr,
    dma5_reg2e_srcloop_start_addr: Dma5Reg2eSrcloopStartAddr,
    dma5_reg2f_mux_reqs: Dma5Reg2fMuxReqs,
    dma0_reg30_int_cnts: Dma0Reg30IntCnts,
    dma1_reg31_int_cnts: Dma1Reg31IntCnts,
    dma2_reg32_int_cnts: Dma2Reg32IntCnts,
    dma3_reg32_int_cnts: Dma3Reg32IntCnts,
    dma4_reg34_int_cnts: Dma4Reg34IntCnts,
    dma5_reg35_int_cnts: Dma5Reg35IntCnts,
    _reserved54: [u8; 0x04],
    dma_reg37_prio_mode: DmaReg37PrioMode,
    dma_reg38_dma_int_status: DmaReg38DmaIntStatus,
}
impl RegisterBlock {
    #[doc = "0x00 - dma0_reg0_conf register"]
    #[inline(always)]
    pub const fn dma0_reg0_conf(&self) -> &Dma0Reg0Conf {
        &self.dma0_reg0_conf
    }
    #[doc = "0x04 - dma0_reg1_dst_start_addr register"]
    #[inline(always)]
    pub const fn dma0_reg1_dst_start_addr(&self) -> &Dma0Reg1DstStartAddr {
        &self.dma0_reg1_dst_start_addr
    }
    #[doc = "0x08 - dma0_reg2_src_start_addr register"]
    #[inline(always)]
    pub const fn dma0_reg2_src_start_addr(&self) -> &Dma0Reg2SrcStartAddr {
        &self.dma0_reg2_src_start_addr
    }
    #[doc = "0x0c - dma0_reg3_dstloop_end_addr register"]
    #[inline(always)]
    pub const fn dma0_reg3_dstloop_end_addr(&self) -> &Dma0Reg3DstloopEndAddr {
        &self.dma0_reg3_dstloop_end_addr
    }
    #[doc = "0x10 - dma0_reg4_dstloop_start_addr register"]
    #[inline(always)]
    pub const fn dma0_reg4_dstloop_start_addr(&self) -> &Dma0Reg4DstloopStartAddr {
        &self.dma0_reg4_dstloop_start_addr
    }
    #[doc = "0x14 - dma0_reg5_srcloop_end_addr register"]
    #[inline(always)]
    pub const fn dma0_reg5_srcloop_end_addr(&self) -> &Dma0Reg5SrcloopEndAddr {
        &self.dma0_reg5_srcloop_end_addr
    }
    #[doc = "0x18 - dma0_reg6_srcloop_start_addr register"]
    #[inline(always)]
    pub const fn dma0_reg6_srcloop_start_addr(&self) -> &Dma0Reg6SrcloopStartAddr {
        &self.dma0_reg6_srcloop_start_addr
    }
    #[doc = "0x1c - dma0_reg7_mux_reqs register"]
    #[inline(always)]
    pub const fn dma0_reg7_mux_reqs(&self) -> &Dma0Reg7MuxReqs {
        &self.dma0_reg7_mux_reqs
    }
    #[doc = "0x20 - dma1_reg8_conf register"]
    #[inline(always)]
    pub const fn dma1_reg8_conf(&self) -> &Dma1Reg8Conf {
        &self.dma1_reg8_conf
    }
    #[doc = "0x24 - dma1_reg9_dst_start_addr register"]
    #[inline(always)]
    pub const fn dma1_reg9_dst_start_addr(&self) -> &Dma1Reg9DstStartAddr {
        &self.dma1_reg9_dst_start_addr
    }
    #[doc = "0x28 - dma1_rega_src_start_addr register"]
    #[inline(always)]
    pub const fn dma1_rega_src_start_addr(&self) -> &Dma1RegaSrcStartAddr {
        &self.dma1_rega_src_start_addr
    }
    #[doc = "0x2c - dma1_regb_dstloop_end_addr register"]
    #[inline(always)]
    pub const fn dma1_regb_dstloop_end_addr(&self) -> &Dma1RegbDstloopEndAddr {
        &self.dma1_regb_dstloop_end_addr
    }
    #[doc = "0x30 - dma1_regc_dstloop_start_addr register"]
    #[inline(always)]
    pub const fn dma1_regc_dstloop_start_addr(&self) -> &Dma1RegcDstloopStartAddr {
        &self.dma1_regc_dstloop_start_addr
    }
    #[doc = "0x34 - dma1_regd_srcloop_end_addr register"]
    #[inline(always)]
    pub const fn dma1_regd_srcloop_end_addr(&self) -> &Dma1RegdSrcloopEndAddr {
        &self.dma1_regd_srcloop_end_addr
    }
    #[doc = "0x38 - dma1_rege_srcloop_start_addr register"]
    #[inline(always)]
    pub const fn dma1_rege_srcloop_start_addr(&self) -> &Dma1RegeSrcloopStartAddr {
        &self.dma1_rege_srcloop_start_addr
    }
    #[doc = "0x3c - dma1_regf_mux_reqs register"]
    #[inline(always)]
    pub const fn dma1_regf_mux_reqs(&self) -> &Dma1RegfMuxReqs {
        &self.dma1_regf_mux_reqs
    }
    #[doc = "0x40 - dma2_reg10_conf register"]
    #[inline(always)]
    pub const fn dma2_reg10_conf(&self) -> &Dma2Reg10Conf {
        &self.dma2_reg10_conf
    }
    #[doc = "0x44 - dma2_reg11_dst_start_addr register"]
    #[inline(always)]
    pub const fn dma2_reg11_dst_start_addr(&self) -> &Dma2Reg11DstStartAddr {
        &self.dma2_reg11_dst_start_addr
    }
    #[doc = "0x48 - dma2_reg12_src_start_addr register"]
    #[inline(always)]
    pub const fn dma2_reg12_src_start_addr(&self) -> &Dma2Reg12SrcStartAddr {
        &self.dma2_reg12_src_start_addr
    }
    #[doc = "0x4c - dma2_reg13_dstloop_end_addr register"]
    #[inline(always)]
    pub const fn dma2_reg13_dstloop_end_addr(&self) -> &Dma2Reg13DstloopEndAddr {
        &self.dma2_reg13_dstloop_end_addr
    }
    #[doc = "0x50 - dma2_reg14_dstloop_start_addr register"]
    #[inline(always)]
    pub const fn dma2_reg14_dstloop_start_addr(&self) -> &Dma2Reg14DstloopStartAddr {
        &self.dma2_reg14_dstloop_start_addr
    }
    #[doc = "0x54 - dma2_reg15_srcloop_end_addr register"]
    #[inline(always)]
    pub const fn dma2_reg15_srcloop_end_addr(&self) -> &Dma2Reg15SrcloopEndAddr {
        &self.dma2_reg15_srcloop_end_addr
    }
    #[doc = "0x58 - dma2_reg16_srcloop_start_addr register"]
    #[inline(always)]
    pub const fn dma2_reg16_srcloop_start_addr(&self) -> &Dma2Reg16SrcloopStartAddr {
        &self.dma2_reg16_srcloop_start_addr
    }
    #[doc = "0x5c - dma2_reg17_mux_reqs register"]
    #[inline(always)]
    pub const fn dma2_reg17_mux_reqs(&self) -> &Dma2Reg17MuxReqs {
        &self.dma2_reg17_mux_reqs
    }
    #[doc = "0x60 - dma3_reg18_conf register"]
    #[inline(always)]
    pub const fn dma3_reg18_conf(&self) -> &Dma3Reg18Conf {
        &self.dma3_reg18_conf
    }
    #[doc = "0x64 - dma3_reg19_dst_start_addr register"]
    #[inline(always)]
    pub const fn dma3_reg19_dst_start_addr(&self) -> &Dma3Reg19DstStartAddr {
        &self.dma3_reg19_dst_start_addr
    }
    #[doc = "0x68 - dma3_reg1a_src_start_addr register"]
    #[inline(always)]
    pub const fn dma3_reg1a_src_start_addr(&self) -> &Dma3Reg1aSrcStartAddr {
        &self.dma3_reg1a_src_start_addr
    }
    #[doc = "0x6c - dma3_reg1b_dstloop_end_addr register"]
    #[inline(always)]
    pub const fn dma3_reg1b_dstloop_end_addr(&self) -> &Dma3Reg1bDstloopEndAddr {
        &self.dma3_reg1b_dstloop_end_addr
    }
    #[doc = "0x70 - dma3_reg1c_dstloop_start_addr register"]
    #[inline(always)]
    pub const fn dma3_reg1c_dstloop_start_addr(&self) -> &Dma3Reg1cDstloopStartAddr {
        &self.dma3_reg1c_dstloop_start_addr
    }
    #[doc = "0x74 - dma3_reg1d_srcloop_end_addr register"]
    #[inline(always)]
    pub const fn dma3_reg1d_srcloop_end_addr(&self) -> &Dma3Reg1dSrcloopEndAddr {
        &self.dma3_reg1d_srcloop_end_addr
    }
    #[doc = "0x78 - dma3_reg1e_srcloop_start_addr register"]
    #[inline(always)]
    pub const fn dma3_reg1e_srcloop_start_addr(&self) -> &Dma3Reg1eSrcloopStartAddr {
        &self.dma3_reg1e_srcloop_start_addr
    }
    #[doc = "0x7c - dma3_reg1f_mux_reqs register"]
    #[inline(always)]
    pub const fn dma3_reg1f_mux_reqs(&self) -> &Dma3Reg1fMuxReqs {
        &self.dma3_reg1f_mux_reqs
    }
    #[doc = "0x80 - dma4_reg20_conf register"]
    #[inline(always)]
    pub const fn dma4_reg20_conf(&self) -> &Dma4Reg20Conf {
        &self.dma4_reg20_conf
    }
    #[doc = "0x84 - dma4_reg21_dst_start_addr register"]
    #[inline(always)]
    pub const fn dma4_reg21_dst_start_addr(&self) -> &Dma4Reg21DstStartAddr {
        &self.dma4_reg21_dst_start_addr
    }
    #[doc = "0x88 - dma4_reg22_src_start_addr register"]
    #[inline(always)]
    pub const fn dma4_reg22_src_start_addr(&self) -> &Dma4Reg22SrcStartAddr {
        &self.dma4_reg22_src_start_addr
    }
    #[doc = "0x8c - dma4_reg23_dstloop_end_addr register"]
    #[inline(always)]
    pub const fn dma4_reg23_dstloop_end_addr(&self) -> &Dma4Reg23DstloopEndAddr {
        &self.dma4_reg23_dstloop_end_addr
    }
    #[doc = "0x90 - dma4_reg24_dstloop_start_addr register"]
    #[inline(always)]
    pub const fn dma4_reg24_dstloop_start_addr(&self) -> &Dma4Reg24DstloopStartAddr {
        &self.dma4_reg24_dstloop_start_addr
    }
    #[doc = "0x94 - dma4_reg25_srcloop_end_addr register"]
    #[inline(always)]
    pub const fn dma4_reg25_srcloop_end_addr(&self) -> &Dma4Reg25SrcloopEndAddr {
        &self.dma4_reg25_srcloop_end_addr
    }
    #[doc = "0x98 - dma4_reg26_srcloop_start_addr register"]
    #[inline(always)]
    pub const fn dma4_reg26_srcloop_start_addr(&self) -> &Dma4Reg26SrcloopStartAddr {
        &self.dma4_reg26_srcloop_start_addr
    }
    #[doc = "0x9c - dma4_reg27_mux_reqs register"]
    #[inline(always)]
    pub const fn dma4_reg27_mux_reqs(&self) -> &Dma4Reg27MuxReqs {
        &self.dma4_reg27_mux_reqs
    }
    #[doc = "0xa0 - dma5_reg28_conf register"]
    #[inline(always)]
    pub const fn dma5_reg28_conf(&self) -> &Dma5Reg28Conf {
        &self.dma5_reg28_conf
    }
    #[doc = "0xa4 - dma5_reg29_dst_start_addr register"]
    #[inline(always)]
    pub const fn dma5_reg29_dst_start_addr(&self) -> &Dma5Reg29DstStartAddr {
        &self.dma5_reg29_dst_start_addr
    }
    #[doc = "0xa8 - dma5_reg2a_src_start_addr register"]
    #[inline(always)]
    pub const fn dma5_reg2a_src_start_addr(&self) -> &Dma5Reg2aSrcStartAddr {
        &self.dma5_reg2a_src_start_addr
    }
    #[doc = "0xac - dma5_reg2b_dstloop_end_addr register"]
    #[inline(always)]
    pub const fn dma5_reg2b_dstloop_end_addr(&self) -> &Dma5Reg2bDstloopEndAddr {
        &self.dma5_reg2b_dstloop_end_addr
    }
    #[doc = "0xb0 - dma5_reg2c_dstloop_start_addr register"]
    #[inline(always)]
    pub const fn dma5_reg2c_dstloop_start_addr(&self) -> &Dma5Reg2cDstloopStartAddr {
        &self.dma5_reg2c_dstloop_start_addr
    }
    #[doc = "0xb4 - dma5_reg2d_srcloop_end_addr register"]
    #[inline(always)]
    pub const fn dma5_reg2d_srcloop_end_addr(&self) -> &Dma5Reg2dSrcloopEndAddr {
        &self.dma5_reg2d_srcloop_end_addr
    }
    #[doc = "0xb8 - dma5_reg2e_srcloop_start_addr register"]
    #[inline(always)]
    pub const fn dma5_reg2e_srcloop_start_addr(&self) -> &Dma5Reg2eSrcloopStartAddr {
        &self.dma5_reg2e_srcloop_start_addr
    }
    #[doc = "0xbc - dma5_reg2f_mux_reqs register"]
    #[inline(always)]
    pub const fn dma5_reg2f_mux_reqs(&self) -> &Dma5Reg2fMuxReqs {
        &self.dma5_reg2f_mux_reqs
    }
    #[doc = "0xc0 - dma0_reg30_int_cnts register"]
    #[inline(always)]
    pub const fn dma0_reg30_int_cnts(&self) -> &Dma0Reg30IntCnts {
        &self.dma0_reg30_int_cnts
    }
    #[doc = "0xc4 - dma1_reg31_int_cnts register"]
    #[inline(always)]
    pub const fn dma1_reg31_int_cnts(&self) -> &Dma1Reg31IntCnts {
        &self.dma1_reg31_int_cnts
    }
    #[doc = "0xc8 - dma2_reg32_int_cnts register"]
    #[inline(always)]
    pub const fn dma2_reg32_int_cnts(&self) -> &Dma2Reg32IntCnts {
        &self.dma2_reg32_int_cnts
    }
    #[doc = "0xcc - dma3_reg32_int_cnts register"]
    #[inline(always)]
    pub const fn dma3_reg32_int_cnts(&self) -> &Dma3Reg32IntCnts {
        &self.dma3_reg32_int_cnts
    }
    #[doc = "0xd0 - dma4_reg34_int_cnts register"]
    #[inline(always)]
    pub const fn dma4_reg34_int_cnts(&self) -> &Dma4Reg34IntCnts {
        &self.dma4_reg34_int_cnts
    }
    #[doc = "0xd4 - dma5_reg35_int_cnts register"]
    #[inline(always)]
    pub const fn dma5_reg35_int_cnts(&self) -> &Dma5Reg35IntCnts {
        &self.dma5_reg35_int_cnts
    }
    #[doc = "0xdc - dma_reg37_prio_mode register"]
    #[inline(always)]
    pub const fn dma_reg37_prio_mode(&self) -> &DmaReg37PrioMode {
        &self.dma_reg37_prio_mode
    }
    #[doc = "0xe0 - dma_reg38_dma_int_status register"]
    #[inline(always)]
    pub const fn dma_reg38_dma_int_status(&self) -> &DmaReg38DmaIntStatus {
        &self.dma_reg38_dma_int_status
    }
}
#[doc = "dma0_reg0_conf (rw) register accessor: dma0_reg0_conf register\n\nYou can [`read`](crate::Reg::read) this register and get [`dma0_reg0_conf::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma0_reg0_conf::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma0_reg0_conf`] module"]
#[doc(alias = "dma0_reg0_conf")]
pub type Dma0Reg0Conf = crate::Reg<dma0_reg0_conf::Dma0Reg0ConfSpec>;
#[doc = "dma0_reg0_conf register"]
pub mod dma0_reg0_conf;
#[doc = "dma0_reg1_dst_start_addr (rw) register accessor: dma0_reg1_dst_start_addr register\n\nYou can [`read`](crate::Reg::read) this register and get [`dma0_reg1_dst_start_addr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma0_reg1_dst_start_addr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma0_reg1_dst_start_addr`] module"]
#[doc(alias = "dma0_reg1_dst_start_addr")]
pub type Dma0Reg1DstStartAddr = crate::Reg<dma0_reg1_dst_start_addr::Dma0Reg1DstStartAddrSpec>;
#[doc = "dma0_reg1_dst_start_addr register"]
pub mod dma0_reg1_dst_start_addr;
#[doc = "dma0_reg2_src_start_addr (rw) register accessor: dma0_reg2_src_start_addr register\n\nYou can [`read`](crate::Reg::read) this register and get [`dma0_reg2_src_start_addr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma0_reg2_src_start_addr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma0_reg2_src_start_addr`] module"]
#[doc(alias = "dma0_reg2_src_start_addr")]
pub type Dma0Reg2SrcStartAddr = crate::Reg<dma0_reg2_src_start_addr::Dma0Reg2SrcStartAddrSpec>;
#[doc = "dma0_reg2_src_start_addr register"]
pub mod dma0_reg2_src_start_addr;
#[doc = "dma0_reg3_dstloop_end_addr (rw) register accessor: dma0_reg3_dstloop_end_addr register\n\nYou can [`read`](crate::Reg::read) this register and get [`dma0_reg3_dstloop_end_addr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma0_reg3_dstloop_end_addr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma0_reg3_dstloop_end_addr`] module"]
#[doc(alias = "dma0_reg3_dstloop_end_addr")]
pub type Dma0Reg3DstloopEndAddr = crate::Reg<dma0_reg3_dstloop_end_addr::Dma0Reg3DstloopEndAddrSpec>;
#[doc = "dma0_reg3_dstloop_end_addr register"]
pub mod dma0_reg3_dstloop_end_addr;
#[doc = "dma0_reg4_dstloop_start_addr (rw) register accessor: dma0_reg4_dstloop_start_addr register\n\nYou can [`read`](crate::Reg::read) this register and get [`dma0_reg4_dstloop_start_addr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma0_reg4_dstloop_start_addr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma0_reg4_dstloop_start_addr`] module"]
#[doc(alias = "dma0_reg4_dstloop_start_addr")]
pub type Dma0Reg4DstloopStartAddr = crate::Reg<dma0_reg4_dstloop_start_addr::Dma0Reg4DstloopStartAddrSpec>;
#[doc = "dma0_reg4_dstloop_start_addr register"]
pub mod dma0_reg4_dstloop_start_addr;
#[doc = "dma0_reg5_srcloop_end_addr (rw) register accessor: dma0_reg5_srcloop_end_addr register\n\nYou can [`read`](crate::Reg::read) this register and get [`dma0_reg5_srcloop_end_addr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma0_reg5_srcloop_end_addr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma0_reg5_srcloop_end_addr`] module"]
#[doc(alias = "dma0_reg5_srcloop_end_addr")]
pub type Dma0Reg5SrcloopEndAddr = crate::Reg<dma0_reg5_srcloop_end_addr::Dma0Reg5SrcloopEndAddrSpec>;
#[doc = "dma0_reg5_srcloop_end_addr register"]
pub mod dma0_reg5_srcloop_end_addr;
#[doc = "dma0_reg6_srcloop_start_addr (rw) register accessor: dma0_reg6_srcloop_start_addr register\n\nYou can [`read`](crate::Reg::read) this register and get [`dma0_reg6_srcloop_start_addr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma0_reg6_srcloop_start_addr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma0_reg6_srcloop_start_addr`] module"]
#[doc(alias = "dma0_reg6_srcloop_start_addr")]
pub type Dma0Reg6SrcloopStartAddr = crate::Reg<dma0_reg6_srcloop_start_addr::Dma0Reg6SrcloopStartAddrSpec>;
#[doc = "dma0_reg6_srcloop_start_addr register"]
pub mod dma0_reg6_srcloop_start_addr;
#[doc = "dma0_reg7_mux_reqs (rw) register accessor: dma0_reg7_mux_reqs register\n\nYou can [`read`](crate::Reg::read) this register and get [`dma0_reg7_mux_reqs::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma0_reg7_mux_reqs::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma0_reg7_mux_reqs`] module"]
#[doc(alias = "dma0_reg7_mux_reqs")]
pub type Dma0Reg7MuxReqs = crate::Reg<dma0_reg7_mux_reqs::Dma0Reg7MuxReqsSpec>;
#[doc = "dma0_reg7_mux_reqs register"]
pub mod dma0_reg7_mux_reqs;
#[doc = "dma1_reg8_conf (rw) register accessor: dma1_reg8_conf register\n\nYou can [`read`](crate::Reg::read) this register and get [`dma1_reg8_conf::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma1_reg8_conf::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma1_reg8_conf`] module"]
#[doc(alias = "dma1_reg8_conf")]
pub type Dma1Reg8Conf = crate::Reg<dma1_reg8_conf::Dma1Reg8ConfSpec>;
#[doc = "dma1_reg8_conf register"]
pub mod dma1_reg8_conf;
#[doc = "dma1_reg9_dst_start_addr (rw) register accessor: dma1_reg9_dst_start_addr register\n\nYou can [`read`](crate::Reg::read) this register and get [`dma1_reg9_dst_start_addr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma1_reg9_dst_start_addr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma1_reg9_dst_start_addr`] module"]
#[doc(alias = "dma1_reg9_dst_start_addr")]
pub type Dma1Reg9DstStartAddr = crate::Reg<dma1_reg9_dst_start_addr::Dma1Reg9DstStartAddrSpec>;
#[doc = "dma1_reg9_dst_start_addr register"]
pub mod dma1_reg9_dst_start_addr;
#[doc = "dma1_rega_src_start_addr (rw) register accessor: dma1_rega_src_start_addr register\n\nYou can [`read`](crate::Reg::read) this register and get [`dma1_rega_src_start_addr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma1_rega_src_start_addr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma1_rega_src_start_addr`] module"]
#[doc(alias = "dma1_rega_src_start_addr")]
pub type Dma1RegaSrcStartAddr = crate::Reg<dma1_rega_src_start_addr::Dma1RegaSrcStartAddrSpec>;
#[doc = "dma1_rega_src_start_addr register"]
pub mod dma1_rega_src_start_addr;
#[doc = "dma1_regb_dstloop_end_addr (rw) register accessor: dma1_regb_dstloop_end_addr register\n\nYou can [`read`](crate::Reg::read) this register and get [`dma1_regb_dstloop_end_addr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma1_regb_dstloop_end_addr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma1_regb_dstloop_end_addr`] module"]
#[doc(alias = "dma1_regb_dstloop_end_addr")]
pub type Dma1RegbDstloopEndAddr = crate::Reg<dma1_regb_dstloop_end_addr::Dma1RegbDstloopEndAddrSpec>;
#[doc = "dma1_regb_dstloop_end_addr register"]
pub mod dma1_regb_dstloop_end_addr;
#[doc = "dma1_regc_dstloop_start_addr (rw) register accessor: dma1_regc_dstloop_start_addr register\n\nYou can [`read`](crate::Reg::read) this register and get [`dma1_regc_dstloop_start_addr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma1_regc_dstloop_start_addr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma1_regc_dstloop_start_addr`] module"]
#[doc(alias = "dma1_regc_dstloop_start_addr")]
pub type Dma1RegcDstloopStartAddr = crate::Reg<dma1_regc_dstloop_start_addr::Dma1RegcDstloopStartAddrSpec>;
#[doc = "dma1_regc_dstloop_start_addr register"]
pub mod dma1_regc_dstloop_start_addr;
#[doc = "dma1_regd_srcloop_end_addr (rw) register accessor: dma1_regd_srcloop_end_addr register\n\nYou can [`read`](crate::Reg::read) this register and get [`dma1_regd_srcloop_end_addr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma1_regd_srcloop_end_addr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma1_regd_srcloop_end_addr`] module"]
#[doc(alias = "dma1_regd_srcloop_end_addr")]
pub type Dma1RegdSrcloopEndAddr = crate::Reg<dma1_regd_srcloop_end_addr::Dma1RegdSrcloopEndAddrSpec>;
#[doc = "dma1_regd_srcloop_end_addr register"]
pub mod dma1_regd_srcloop_end_addr;
#[doc = "dma1_rege_srcloop_start_addr (rw) register accessor: dma1_rege_srcloop_start_addr register\n\nYou can [`read`](crate::Reg::read) this register and get [`dma1_rege_srcloop_start_addr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma1_rege_srcloop_start_addr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma1_rege_srcloop_start_addr`] module"]
#[doc(alias = "dma1_rege_srcloop_start_addr")]
pub type Dma1RegeSrcloopStartAddr = crate::Reg<dma1_rege_srcloop_start_addr::Dma1RegeSrcloopStartAddrSpec>;
#[doc = "dma1_rege_srcloop_start_addr register"]
pub mod dma1_rege_srcloop_start_addr;
#[doc = "dma1_regf_mux_reqs (rw) register accessor: dma1_regf_mux_reqs register\n\nYou can [`read`](crate::Reg::read) this register and get [`dma1_regf_mux_reqs::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma1_regf_mux_reqs::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma1_regf_mux_reqs`] module"]
#[doc(alias = "dma1_regf_mux_reqs")]
pub type Dma1RegfMuxReqs = crate::Reg<dma1_regf_mux_reqs::Dma1RegfMuxReqsSpec>;
#[doc = "dma1_regf_mux_reqs register"]
pub mod dma1_regf_mux_reqs;
#[doc = "dma2_reg10_conf (rw) register accessor: dma2_reg10_conf register\n\nYou can [`read`](crate::Reg::read) this register and get [`dma2_reg10_conf::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma2_reg10_conf::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma2_reg10_conf`] module"]
#[doc(alias = "dma2_reg10_conf")]
pub type Dma2Reg10Conf = crate::Reg<dma2_reg10_conf::Dma2Reg10ConfSpec>;
#[doc = "dma2_reg10_conf register"]
pub mod dma2_reg10_conf;
#[doc = "dma2_reg11_dst_start_addr (rw) register accessor: dma2_reg11_dst_start_addr register\n\nYou can [`read`](crate::Reg::read) this register and get [`dma2_reg11_dst_start_addr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma2_reg11_dst_start_addr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma2_reg11_dst_start_addr`] module"]
#[doc(alias = "dma2_reg11_dst_start_addr")]
pub type Dma2Reg11DstStartAddr = crate::Reg<dma2_reg11_dst_start_addr::Dma2Reg11DstStartAddrSpec>;
#[doc = "dma2_reg11_dst_start_addr register"]
pub mod dma2_reg11_dst_start_addr;
#[doc = "dma2_reg12_src_start_addr (rw) register accessor: dma2_reg12_src_start_addr register\n\nYou can [`read`](crate::Reg::read) this register and get [`dma2_reg12_src_start_addr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma2_reg12_src_start_addr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma2_reg12_src_start_addr`] module"]
#[doc(alias = "dma2_reg12_src_start_addr")]
pub type Dma2Reg12SrcStartAddr = crate::Reg<dma2_reg12_src_start_addr::Dma2Reg12SrcStartAddrSpec>;
#[doc = "dma2_reg12_src_start_addr register"]
pub mod dma2_reg12_src_start_addr;
#[doc = "dma2_reg13_dstloop_end_addr (rw) register accessor: dma2_reg13_dstloop_end_addr register\n\nYou can [`read`](crate::Reg::read) this register and get [`dma2_reg13_dstloop_end_addr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma2_reg13_dstloop_end_addr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma2_reg13_dstloop_end_addr`] module"]
#[doc(alias = "dma2_reg13_dstloop_end_addr")]
pub type Dma2Reg13DstloopEndAddr = crate::Reg<dma2_reg13_dstloop_end_addr::Dma2Reg13DstloopEndAddrSpec>;
#[doc = "dma2_reg13_dstloop_end_addr register"]
pub mod dma2_reg13_dstloop_end_addr;
#[doc = "dma2_reg14_dstloop_start_addr (rw) register accessor: dma2_reg14_dstloop_start_addr register\n\nYou can [`read`](crate::Reg::read) this register and get [`dma2_reg14_dstloop_start_addr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma2_reg14_dstloop_start_addr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma2_reg14_dstloop_start_addr`] module"]
#[doc(alias = "dma2_reg14_dstloop_start_addr")]
pub type Dma2Reg14DstloopStartAddr = crate::Reg<dma2_reg14_dstloop_start_addr::Dma2Reg14DstloopStartAddrSpec>;
#[doc = "dma2_reg14_dstloop_start_addr register"]
pub mod dma2_reg14_dstloop_start_addr;
#[doc = "dma2_reg15_srcloop_end_addr (rw) register accessor: dma2_reg15_srcloop_end_addr register\n\nYou can [`read`](crate::Reg::read) this register and get [`dma2_reg15_srcloop_end_addr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma2_reg15_srcloop_end_addr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma2_reg15_srcloop_end_addr`] module"]
#[doc(alias = "dma2_reg15_srcloop_end_addr")]
pub type Dma2Reg15SrcloopEndAddr = crate::Reg<dma2_reg15_srcloop_end_addr::Dma2Reg15SrcloopEndAddrSpec>;
#[doc = "dma2_reg15_srcloop_end_addr register"]
pub mod dma2_reg15_srcloop_end_addr;
#[doc = "dma2_reg16_srcloop_start_addr (rw) register accessor: dma2_reg16_srcloop_start_addr register\n\nYou can [`read`](crate::Reg::read) this register and get [`dma2_reg16_srcloop_start_addr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma2_reg16_srcloop_start_addr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma2_reg16_srcloop_start_addr`] module"]
#[doc(alias = "dma2_reg16_srcloop_start_addr")]
pub type Dma2Reg16SrcloopStartAddr = crate::Reg<dma2_reg16_srcloop_start_addr::Dma2Reg16SrcloopStartAddrSpec>;
#[doc = "dma2_reg16_srcloop_start_addr register"]
pub mod dma2_reg16_srcloop_start_addr;
#[doc = "dma2_reg17_mux_reqs (rw) register accessor: dma2_reg17_mux_reqs register\n\nYou can [`read`](crate::Reg::read) this register and get [`dma2_reg17_mux_reqs::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma2_reg17_mux_reqs::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma2_reg17_mux_reqs`] module"]
#[doc(alias = "dma2_reg17_mux_reqs")]
pub type Dma2Reg17MuxReqs = crate::Reg<dma2_reg17_mux_reqs::Dma2Reg17MuxReqsSpec>;
#[doc = "dma2_reg17_mux_reqs register"]
pub mod dma2_reg17_mux_reqs;
#[doc = "dma3_reg18_conf (rw) register accessor: dma3_reg18_conf register\n\nYou can [`read`](crate::Reg::read) this register and get [`dma3_reg18_conf::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma3_reg18_conf::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma3_reg18_conf`] module"]
#[doc(alias = "dma3_reg18_conf")]
pub type Dma3Reg18Conf = crate::Reg<dma3_reg18_conf::Dma3Reg18ConfSpec>;
#[doc = "dma3_reg18_conf register"]
pub mod dma3_reg18_conf;
#[doc = "dma3_reg19_dst_start_addr (rw) register accessor: dma3_reg19_dst_start_addr register\n\nYou can [`read`](crate::Reg::read) this register and get [`dma3_reg19_dst_start_addr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma3_reg19_dst_start_addr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma3_reg19_dst_start_addr`] module"]
#[doc(alias = "dma3_reg19_dst_start_addr")]
pub type Dma3Reg19DstStartAddr = crate::Reg<dma3_reg19_dst_start_addr::Dma3Reg19DstStartAddrSpec>;
#[doc = "dma3_reg19_dst_start_addr register"]
pub mod dma3_reg19_dst_start_addr;
#[doc = "dma3_reg1a_src_start_addr (rw) register accessor: dma3_reg1a_src_start_addr register\n\nYou can [`read`](crate::Reg::read) this register and get [`dma3_reg1a_src_start_addr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma3_reg1a_src_start_addr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma3_reg1a_src_start_addr`] module"]
#[doc(alias = "dma3_reg1a_src_start_addr")]
pub type Dma3Reg1aSrcStartAddr = crate::Reg<dma3_reg1a_src_start_addr::Dma3Reg1aSrcStartAddrSpec>;
#[doc = "dma3_reg1a_src_start_addr register"]
pub mod dma3_reg1a_src_start_addr;
#[doc = "dma3_reg1b_dstloop_end_addr (rw) register accessor: dma3_reg1b_dstloop_end_addr register\n\nYou can [`read`](crate::Reg::read) this register and get [`dma3_reg1b_dstloop_end_addr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma3_reg1b_dstloop_end_addr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma3_reg1b_dstloop_end_addr`] module"]
#[doc(alias = "dma3_reg1b_dstloop_end_addr")]
pub type Dma3Reg1bDstloopEndAddr = crate::Reg<dma3_reg1b_dstloop_end_addr::Dma3Reg1bDstloopEndAddrSpec>;
#[doc = "dma3_reg1b_dstloop_end_addr register"]
pub mod dma3_reg1b_dstloop_end_addr;
#[doc = "dma3_reg1c_dstloop_start_addr (rw) register accessor: dma3_reg1c_dstloop_start_addr register\n\nYou can [`read`](crate::Reg::read) this register and get [`dma3_reg1c_dstloop_start_addr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma3_reg1c_dstloop_start_addr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma3_reg1c_dstloop_start_addr`] module"]
#[doc(alias = "dma3_reg1c_dstloop_start_addr")]
pub type Dma3Reg1cDstloopStartAddr = crate::Reg<dma3_reg1c_dstloop_start_addr::Dma3Reg1cDstloopStartAddrSpec>;
#[doc = "dma3_reg1c_dstloop_start_addr register"]
pub mod dma3_reg1c_dstloop_start_addr;
#[doc = "dma3_reg1d_srcloop_end_addr (rw) register accessor: dma3_reg1d_srcloop_end_addr register\n\nYou can [`read`](crate::Reg::read) this register and get [`dma3_reg1d_srcloop_end_addr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma3_reg1d_srcloop_end_addr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma3_reg1d_srcloop_end_addr`] module"]
#[doc(alias = "dma3_reg1d_srcloop_end_addr")]
pub type Dma3Reg1dSrcloopEndAddr = crate::Reg<dma3_reg1d_srcloop_end_addr::Dma3Reg1dSrcloopEndAddrSpec>;
#[doc = "dma3_reg1d_srcloop_end_addr register"]
pub mod dma3_reg1d_srcloop_end_addr;
#[doc = "dma3_reg1e_srcloop_start_addr (rw) register accessor: dma3_reg1e_srcloop_start_addr register\n\nYou can [`read`](crate::Reg::read) this register and get [`dma3_reg1e_srcloop_start_addr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma3_reg1e_srcloop_start_addr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma3_reg1e_srcloop_start_addr`] module"]
#[doc(alias = "dma3_reg1e_srcloop_start_addr")]
pub type Dma3Reg1eSrcloopStartAddr = crate::Reg<dma3_reg1e_srcloop_start_addr::Dma3Reg1eSrcloopStartAddrSpec>;
#[doc = "dma3_reg1e_srcloop_start_addr register"]
pub mod dma3_reg1e_srcloop_start_addr;
#[doc = "dma3_reg1f_mux_reqs (rw) register accessor: dma3_reg1f_mux_reqs register\n\nYou can [`read`](crate::Reg::read) this register and get [`dma3_reg1f_mux_reqs::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma3_reg1f_mux_reqs::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma3_reg1f_mux_reqs`] module"]
#[doc(alias = "dma3_reg1f_mux_reqs")]
pub type Dma3Reg1fMuxReqs = crate::Reg<dma3_reg1f_mux_reqs::Dma3Reg1fMuxReqsSpec>;
#[doc = "dma3_reg1f_mux_reqs register"]
pub mod dma3_reg1f_mux_reqs;
#[doc = "dma4_reg20_conf (rw) register accessor: dma4_reg20_conf register\n\nYou can [`read`](crate::Reg::read) this register and get [`dma4_reg20_conf::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma4_reg20_conf::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma4_reg20_conf`] module"]
#[doc(alias = "dma4_reg20_conf")]
pub type Dma4Reg20Conf = crate::Reg<dma4_reg20_conf::Dma4Reg20ConfSpec>;
#[doc = "dma4_reg20_conf register"]
pub mod dma4_reg20_conf;
#[doc = "dma4_reg21_dst_start_addr (rw) register accessor: dma4_reg21_dst_start_addr register\n\nYou can [`read`](crate::Reg::read) this register and get [`dma4_reg21_dst_start_addr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma4_reg21_dst_start_addr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma4_reg21_dst_start_addr`] module"]
#[doc(alias = "dma4_reg21_dst_start_addr")]
pub type Dma4Reg21DstStartAddr = crate::Reg<dma4_reg21_dst_start_addr::Dma4Reg21DstStartAddrSpec>;
#[doc = "dma4_reg21_dst_start_addr register"]
pub mod dma4_reg21_dst_start_addr;
#[doc = "dma4_reg22_src_start_addr (rw) register accessor: dma4_reg22_src_start_addr register\n\nYou can [`read`](crate::Reg::read) this register and get [`dma4_reg22_src_start_addr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma4_reg22_src_start_addr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma4_reg22_src_start_addr`] module"]
#[doc(alias = "dma4_reg22_src_start_addr")]
pub type Dma4Reg22SrcStartAddr = crate::Reg<dma4_reg22_src_start_addr::Dma4Reg22SrcStartAddrSpec>;
#[doc = "dma4_reg22_src_start_addr register"]
pub mod dma4_reg22_src_start_addr;
#[doc = "dma4_reg23_dstloop_end_addr (rw) register accessor: dma4_reg23_dstloop_end_addr register\n\nYou can [`read`](crate::Reg::read) this register and get [`dma4_reg23_dstloop_end_addr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma4_reg23_dstloop_end_addr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma4_reg23_dstloop_end_addr`] module"]
#[doc(alias = "dma4_reg23_dstloop_end_addr")]
pub type Dma4Reg23DstloopEndAddr = crate::Reg<dma4_reg23_dstloop_end_addr::Dma4Reg23DstloopEndAddrSpec>;
#[doc = "dma4_reg23_dstloop_end_addr register"]
pub mod dma4_reg23_dstloop_end_addr;
#[doc = "dma4_reg24_dstloop_start_addr (rw) register accessor: dma4_reg24_dstloop_start_addr register\n\nYou can [`read`](crate::Reg::read) this register and get [`dma4_reg24_dstloop_start_addr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma4_reg24_dstloop_start_addr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma4_reg24_dstloop_start_addr`] module"]
#[doc(alias = "dma4_reg24_dstloop_start_addr")]
pub type Dma4Reg24DstloopStartAddr = crate::Reg<dma4_reg24_dstloop_start_addr::Dma4Reg24DstloopStartAddrSpec>;
#[doc = "dma4_reg24_dstloop_start_addr register"]
pub mod dma4_reg24_dstloop_start_addr;
#[doc = "dma4_reg25_srcloop_end_addr (rw) register accessor: dma4_reg25_srcloop_end_addr register\n\nYou can [`read`](crate::Reg::read) this register and get [`dma4_reg25_srcloop_end_addr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma4_reg25_srcloop_end_addr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma4_reg25_srcloop_end_addr`] module"]
#[doc(alias = "dma4_reg25_srcloop_end_addr")]
pub type Dma4Reg25SrcloopEndAddr = crate::Reg<dma4_reg25_srcloop_end_addr::Dma4Reg25SrcloopEndAddrSpec>;
#[doc = "dma4_reg25_srcloop_end_addr register"]
pub mod dma4_reg25_srcloop_end_addr;
#[doc = "dma4_reg26_srcloop_start_addr (rw) register accessor: dma4_reg26_srcloop_start_addr register\n\nYou can [`read`](crate::Reg::read) this register and get [`dma4_reg26_srcloop_start_addr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma4_reg26_srcloop_start_addr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma4_reg26_srcloop_start_addr`] module"]
#[doc(alias = "dma4_reg26_srcloop_start_addr")]
pub type Dma4Reg26SrcloopStartAddr = crate::Reg<dma4_reg26_srcloop_start_addr::Dma4Reg26SrcloopStartAddrSpec>;
#[doc = "dma4_reg26_srcloop_start_addr register"]
pub mod dma4_reg26_srcloop_start_addr;
#[doc = "dma4_reg27_mux_reqs (rw) register accessor: dma4_reg27_mux_reqs register\n\nYou can [`read`](crate::Reg::read) this register and get [`dma4_reg27_mux_reqs::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma4_reg27_mux_reqs::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma4_reg27_mux_reqs`] module"]
#[doc(alias = "dma4_reg27_mux_reqs")]
pub type Dma4Reg27MuxReqs = crate::Reg<dma4_reg27_mux_reqs::Dma4Reg27MuxReqsSpec>;
#[doc = "dma4_reg27_mux_reqs register"]
pub mod dma4_reg27_mux_reqs;
#[doc = "dma5_reg28_conf (rw) register accessor: dma5_reg28_conf register\n\nYou can [`read`](crate::Reg::read) this register and get [`dma5_reg28_conf::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma5_reg28_conf::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma5_reg28_conf`] module"]
#[doc(alias = "dma5_reg28_conf")]
pub type Dma5Reg28Conf = crate::Reg<dma5_reg28_conf::Dma5Reg28ConfSpec>;
#[doc = "dma5_reg28_conf register"]
pub mod dma5_reg28_conf;
#[doc = "dma5_reg29_dst_start_addr (rw) register accessor: dma5_reg29_dst_start_addr register\n\nYou can [`read`](crate::Reg::read) this register and get [`dma5_reg29_dst_start_addr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma5_reg29_dst_start_addr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma5_reg29_dst_start_addr`] module"]
#[doc(alias = "dma5_reg29_dst_start_addr")]
pub type Dma5Reg29DstStartAddr = crate::Reg<dma5_reg29_dst_start_addr::Dma5Reg29DstStartAddrSpec>;
#[doc = "dma5_reg29_dst_start_addr register"]
pub mod dma5_reg29_dst_start_addr;
#[doc = "dma5_reg2a_src_start_addr (rw) register accessor: dma5_reg2a_src_start_addr register\n\nYou can [`read`](crate::Reg::read) this register and get [`dma5_reg2a_src_start_addr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma5_reg2a_src_start_addr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma5_reg2a_src_start_addr`] module"]
#[doc(alias = "dma5_reg2a_src_start_addr")]
pub type Dma5Reg2aSrcStartAddr = crate::Reg<dma5_reg2a_src_start_addr::Dma5Reg2aSrcStartAddrSpec>;
#[doc = "dma5_reg2a_src_start_addr register"]
pub mod dma5_reg2a_src_start_addr;
#[doc = "dma5_reg2b_dstloop_end_addr (rw) register accessor: dma5_reg2b_dstloop_end_addr register\n\nYou can [`read`](crate::Reg::read) this register and get [`dma5_reg2b_dstloop_end_addr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma5_reg2b_dstloop_end_addr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma5_reg2b_dstloop_end_addr`] module"]
#[doc(alias = "dma5_reg2b_dstloop_end_addr")]
pub type Dma5Reg2bDstloopEndAddr = crate::Reg<dma5_reg2b_dstloop_end_addr::Dma5Reg2bDstloopEndAddrSpec>;
#[doc = "dma5_reg2b_dstloop_end_addr register"]
pub mod dma5_reg2b_dstloop_end_addr;
#[doc = "dma5_reg2c_dstloop_start_addr (rw) register accessor: dma5_reg2c_dstloop_start_addr register\n\nYou can [`read`](crate::Reg::read) this register and get [`dma5_reg2c_dstloop_start_addr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma5_reg2c_dstloop_start_addr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma5_reg2c_dstloop_start_addr`] module"]
#[doc(alias = "dma5_reg2c_dstloop_start_addr")]
pub type Dma5Reg2cDstloopStartAddr = crate::Reg<dma5_reg2c_dstloop_start_addr::Dma5Reg2cDstloopStartAddrSpec>;
#[doc = "dma5_reg2c_dstloop_start_addr register"]
pub mod dma5_reg2c_dstloop_start_addr;
#[doc = "dma5_reg2d_srcloop_end_addr (rw) register accessor: dma5_reg2d_srcloop_end_addr register\n\nYou can [`read`](crate::Reg::read) this register and get [`dma5_reg2d_srcloop_end_addr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma5_reg2d_srcloop_end_addr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma5_reg2d_srcloop_end_addr`] module"]
#[doc(alias = "dma5_reg2d_srcloop_end_addr")]
pub type Dma5Reg2dSrcloopEndAddr = crate::Reg<dma5_reg2d_srcloop_end_addr::Dma5Reg2dSrcloopEndAddrSpec>;
#[doc = "dma5_reg2d_srcloop_end_addr register"]
pub mod dma5_reg2d_srcloop_end_addr;
#[doc = "dma5_reg2e_srcloop_start_addr (rw) register accessor: dma5_reg2e_srcloop_start_addr register\n\nYou can [`read`](crate::Reg::read) this register and get [`dma5_reg2e_srcloop_start_addr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma5_reg2e_srcloop_start_addr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma5_reg2e_srcloop_start_addr`] module"]
#[doc(alias = "dma5_reg2e_srcloop_start_addr")]
pub type Dma5Reg2eSrcloopStartAddr = crate::Reg<dma5_reg2e_srcloop_start_addr::Dma5Reg2eSrcloopStartAddrSpec>;
#[doc = "dma5_reg2e_srcloop_start_addr register"]
pub mod dma5_reg2e_srcloop_start_addr;
#[doc = "dma5_reg2f_mux_reqs (rw) register accessor: dma5_reg2f_mux_reqs register\n\nYou can [`read`](crate::Reg::read) this register and get [`dma5_reg2f_mux_reqs::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma5_reg2f_mux_reqs::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma5_reg2f_mux_reqs`] module"]
#[doc(alias = "dma5_reg2f_mux_reqs")]
pub type Dma5Reg2fMuxReqs = crate::Reg<dma5_reg2f_mux_reqs::Dma5Reg2fMuxReqsSpec>;
#[doc = "dma5_reg2f_mux_reqs register"]
pub mod dma5_reg2f_mux_reqs;
#[doc = "dma0_reg30_int_cnts (rw) register accessor: dma0_reg30_int_cnts register\n\nYou can [`read`](crate::Reg::read) this register and get [`dma0_reg30_int_cnts::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma0_reg30_int_cnts::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma0_reg30_int_cnts`] module"]
#[doc(alias = "dma0_reg30_int_cnts")]
pub type Dma0Reg30IntCnts = crate::Reg<dma0_reg30_int_cnts::Dma0Reg30IntCntsSpec>;
#[doc = "dma0_reg30_int_cnts register"]
pub mod dma0_reg30_int_cnts;
#[doc = "dma1_reg31_int_cnts (rw) register accessor: dma1_reg31_int_cnts register\n\nYou can [`read`](crate::Reg::read) this register and get [`dma1_reg31_int_cnts::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma1_reg31_int_cnts::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma1_reg31_int_cnts`] module"]
#[doc(alias = "dma1_reg31_int_cnts")]
pub type Dma1Reg31IntCnts = crate::Reg<dma1_reg31_int_cnts::Dma1Reg31IntCntsSpec>;
#[doc = "dma1_reg31_int_cnts register"]
pub mod dma1_reg31_int_cnts;
#[doc = "dma2_reg32_int_cnts (rw) register accessor: dma2_reg32_int_cnts register\n\nYou can [`read`](crate::Reg::read) this register and get [`dma2_reg32_int_cnts::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma2_reg32_int_cnts::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma2_reg32_int_cnts`] module"]
#[doc(alias = "dma2_reg32_int_cnts")]
pub type Dma2Reg32IntCnts = crate::Reg<dma2_reg32_int_cnts::Dma2Reg32IntCntsSpec>;
#[doc = "dma2_reg32_int_cnts register"]
pub mod dma2_reg32_int_cnts;
#[doc = "dma3_reg32_int_cnts (rw) register accessor: dma3_reg32_int_cnts register\n\nYou can [`read`](crate::Reg::read) this register and get [`dma3_reg32_int_cnts::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma3_reg32_int_cnts::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma3_reg32_int_cnts`] module"]
#[doc(alias = "dma3_reg32_int_cnts")]
pub type Dma3Reg32IntCnts = crate::Reg<dma3_reg32_int_cnts::Dma3Reg32IntCntsSpec>;
#[doc = "dma3_reg32_int_cnts register"]
pub mod dma3_reg32_int_cnts;
#[doc = "dma4_reg34_int_cnts (rw) register accessor: dma4_reg34_int_cnts register\n\nYou can [`read`](crate::Reg::read) this register and get [`dma4_reg34_int_cnts::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma4_reg34_int_cnts::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma4_reg34_int_cnts`] module"]
#[doc(alias = "dma4_reg34_int_cnts")]
pub type Dma4Reg34IntCnts = crate::Reg<dma4_reg34_int_cnts::Dma4Reg34IntCntsSpec>;
#[doc = "dma4_reg34_int_cnts register"]
pub mod dma4_reg34_int_cnts;
#[doc = "dma5_reg35_int_cnts (rw) register accessor: dma5_reg35_int_cnts register\n\nYou can [`read`](crate::Reg::read) this register and get [`dma5_reg35_int_cnts::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma5_reg35_int_cnts::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma5_reg35_int_cnts`] module"]
#[doc(alias = "dma5_reg35_int_cnts")]
pub type Dma5Reg35IntCnts = crate::Reg<dma5_reg35_int_cnts::Dma5Reg35IntCntsSpec>;
#[doc = "dma5_reg35_int_cnts register"]
pub mod dma5_reg35_int_cnts;
#[doc = "dma_reg37_prio_mode (rw) register accessor: dma_reg37_prio_mode register\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_reg37_prio_mode::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_reg37_prio_mode::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma_reg37_prio_mode`] module"]
#[doc(alias = "dma_reg37_prio_mode")]
pub type DmaReg37PrioMode = crate::Reg<dma_reg37_prio_mode::DmaReg37PrioModeSpec>;
#[doc = "dma_reg37_prio_mode register"]
pub mod dma_reg37_prio_mode;
#[doc = "dma_reg38_dma_int_status (rw) register accessor: dma_reg38_dma_int_status register\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_reg38_dma_int_status::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_reg38_dma_int_status::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma_reg38_dma_int_status`] module"]
#[doc(alias = "dma_reg38_dma_int_status")]
pub type DmaReg38DmaIntStatus = crate::Reg<dma_reg38_dma_int_status::DmaReg38DmaIntStatusSpec>;
#[doc = "dma_reg38_dma_int_status register"]
pub mod dma_reg38_dma_int_status;
