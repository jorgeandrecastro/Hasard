#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    int_raw_ch: (),
    _reserved1: [u8; 0x04],
    int_st_ch0: IntStCh0,
    int_ena_ch: (),
    _reserved3: [u8; 0x04],
    int_clr_ch: (),
    _reserved4: [u8; 0x08],
    int_st_ch1: IntStCh1,
    _reserved5: [u8; 0x0c],
    int_st_ch2: IntStCh2,
    _reserved6: [u8; 0x18],
    ahb_test: AhbTest,
    misc_conf: MiscConf,
    date: Date,
    _reserved9: [u8; 0x24],
    in_conf0_ch: (),
    _reserved10: [u8; 0x04],
    in_conf1_ch0: InConf1Ch0,
    infifo_status_ch0: InfifoStatusCh0,
    in_pop_ch0: InPopCh0,
    in_link_ch: (),
    _reserved14: [u8; 0x04],
    in_state_ch0: InStateCh0,
    in_suc_eof_des_addr_ch0: InSucEofDesAddrCh0,
    in_err_eof_des_addr_ch0: InErrEofDesAddrCh0,
    in_dscr_ch0: InDscrCh0,
    in_dscr_bf0_ch: (),
    _reserved19: [u8; 0x04],
    in_dscr_bf1_ch0: InDscrBf1Ch0,
    in_pri_ch: (),
    _reserved21: [u8; 0x04],
    in_peri_sel_ch: (),
    _reserved22: [u8; 0x30],
    out_conf0_ch: (),
    _reserved23: [u8; 0x04],
    out_conf1_ch: (),
    _reserved24: [u8; 0x04],
    outfifo_status_ch0: OutfifoStatusCh0,
    out_push_ch0: OutPushCh0,
    out_link_ch: (),
    _reserved27: [u8; 0x04],
    out_state_ch0: OutStateCh0,
    out_eof_des_addr_ch: (),
    _reserved29: [u8; 0x04],
    out_eof_bfr_des_addr_ch0: OutEofBfrDesAddrCh0,
    out_dscr_ch0: OutDscrCh0,
    out_dscr_bf0_ch0: OutDscrBf0Ch0,
    out_dscr_bf1_ch0: OutDscrBf1Ch0,
    out_pri_ch: (),
    _reserved34: [u8; 0x04],
    out_peri_sel_ch: (),
    _reserved35: [u8; 0x34],
    in_conf1_ch1: InConf1Ch1,
    infifo_status_ch1: InfifoStatusCh1,
    in_pop_ch1: InPopCh1,
    _reserved38: [u8; 0x04],
    in_state_ch1: InStateCh1,
    in_suc_eof_des_addr_ch1: InSucEofDesAddrCh1,
    in_err_eof_des_addr_ch1: InErrEofDesAddrCh1,
    in_dscr_ch1: InDscrCh1,
    _reserved42: [u8; 0x04],
    in_dscr_bf1_ch1: InDscrBf1Ch1,
    _reserved43: [u8; 0x3c],
    outfifo_status_ch1: OutfifoStatusCh1,
    out_push_ch1: OutPushCh1,
    _reserved45: [u8; 0x04],
    out_state_ch1: OutStateCh1,
    _reserved46: [u8; 0x04],
    out_eof_bfr_des_addr_ch1: OutEofBfrDesAddrCh1,
    out_dscr_ch1: OutDscrCh1,
    out_dscr_bf0_ch1: OutDscrBf0Ch1,
    out_dscr_bf1_ch1: OutDscrBf1Ch1,
    _reserved50: [u8; 0x38],
    in_conf1_ch2: InConf1Ch2,
    infifo_status_ch2: InfifoStatusCh2,
    in_pop_ch2: InPopCh2,
    _reserved53: [u8; 0x04],
    in_state_ch2: InStateCh2,
    in_suc_eof_des_addr_ch2: InSucEofDesAddrCh2,
    in_err_eof_des_addr_ch2: InErrEofDesAddrCh2,
    in_dscr_ch2: InDscrCh2,
    _reserved57: [u8; 0x04],
    in_dscr_bf1_ch2: InDscrBf1Ch2,
    _reserved58: [u8; 0x3c],
    outfifo_status_ch2: OutfifoStatusCh2,
    out_push_ch2: OutPushCh2,
    _reserved60: [u8; 0x04],
    out_state_ch2: OutStateCh2,
    _reserved61: [u8; 0x04],
    out_eof_bfr_des_addr_ch2: OutEofBfrDesAddrCh2,
    out_dscr_ch2: OutDscrCh2,
    out_dscr_bf0_ch2: OutDscrBf0Ch2,
    out_dscr_bf1_ch2: OutDscrBf1Ch2,
}
impl RegisterBlock {
    #[doc = "0x00..0x0c - DMA_INT_RAW_CH%s_REG."]
    #[inline(always)]
    pub const fn int_raw_ch(&self, n: usize) -> &IntRawCh {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { &*core::ptr::from_ref(self).cast::<u8>().add(16 * n).cast() }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x00..0x0c - DMA_INT_RAW_CH%s_REG."]
    #[inline(always)]
    pub fn int_raw_ch_iter(&self) -> impl Iterator<Item = &IntRawCh> {
        (0..3).map(move |n| unsafe { &*core::ptr::from_ref(self).cast::<u8>().add(16 * n).cast() })
    }
    #[doc = "0x04 - DMA_INT_ST_CH0_REG."]
    #[inline(always)]
    pub const fn int_st_ch0(&self) -> &IntStCh0 {
        &self.int_st_ch0
    }
    #[doc = "0x08..0x14 - DMA_INT_ENA_CH%s_REG."]
    #[inline(always)]
    pub const fn int_ena_ch(&self, n: usize) -> &IntEnaCh {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { &*core::ptr::from_ref(self).cast::<u8>().add(8).add(16 * n).cast() }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x08..0x14 - DMA_INT_ENA_CH%s_REG."]
    #[inline(always)]
    pub fn int_ena_ch_iter(&self) -> impl Iterator<Item = &IntEnaCh> {
        (0..3).map(move |n| unsafe { &*core::ptr::from_ref(self).cast::<u8>().add(8).add(16 * n).cast() })
    }
    #[doc = "0x0c..0x18 - DMA_INT_CLR_CH%s_REG."]
    #[inline(always)]
    pub const fn int_clr_ch(&self, n: usize) -> &IntClrCh {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { &*core::ptr::from_ref(self).cast::<u8>().add(12).add(16 * n).cast() }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x0c..0x18 - DMA_INT_CLR_CH%s_REG."]
    #[inline(always)]
    pub fn int_clr_ch_iter(&self) -> impl Iterator<Item = &IntClrCh> {
        (0..3).map(move |n| unsafe { &*core::ptr::from_ref(self).cast::<u8>().add(12).add(16 * n).cast() })
    }
    #[doc = "0x14 - DMA_INT_ST_CH1_REG."]
    #[inline(always)]
    pub const fn int_st_ch1(&self) -> &IntStCh1 {
        &self.int_st_ch1
    }
    #[doc = "0x24 - DMA_INT_ST_CH2_REG."]
    #[inline(always)]
    pub const fn int_st_ch2(&self) -> &IntStCh2 {
        &self.int_st_ch2
    }
    #[doc = "0x40 - DMA_AHB_TEST_REG."]
    #[inline(always)]
    pub const fn ahb_test(&self) -> &AhbTest {
        &self.ahb_test
    }
    #[doc = "0x44 - DMA_MISC_CONF_REG."]
    #[inline(always)]
    pub const fn misc_conf(&self) -> &MiscConf {
        &self.misc_conf
    }
    #[doc = "0x48 - DMA_DATE_REG."]
    #[inline(always)]
    pub const fn date(&self) -> &Date {
        &self.date
    }
    #[doc = "0x70..0x7c - DMA_IN_CONF%s_CH%s_REG."]
    #[inline(always)]
    pub const fn in_conf0_ch(&self, n: usize) -> &InConf0Ch {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { &*core::ptr::from_ref(self).cast::<u8>().add(112).add(192 * n).cast() }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x70..0x7c - DMA_IN_CONF%s_CH%s_REG."]
    #[inline(always)]
    pub fn in_conf0_ch_iter(&self) -> impl Iterator<Item = &InConf0Ch> {
        (0..3).map(move |n| unsafe { &*core::ptr::from_ref(self).cast::<u8>().add(112).add(192 * n).cast() })
    }
    #[doc = "0x74 - DMA_IN_CONF1_CH0_REG."]
    #[inline(always)]
    pub const fn in_conf1_ch0(&self) -> &InConf1Ch0 {
        &self.in_conf1_ch0
    }
    #[doc = "0x78 - DMA_INFIFO_STATUS_CH0_REG."]
    #[inline(always)]
    pub const fn infifo_status_ch0(&self) -> &InfifoStatusCh0 {
        &self.infifo_status_ch0
    }
    #[doc = "0x7c - DMA_IN_POP_CH0_REG."]
    #[inline(always)]
    pub const fn in_pop_ch0(&self) -> &InPopCh0 {
        &self.in_pop_ch0
    }
    #[doc = "0x80..0x8c - DMA_IN_LINK_CH%s_REG."]
    #[inline(always)]
    pub const fn in_link_ch(&self, n: usize) -> &InLinkCh {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { &*core::ptr::from_ref(self).cast::<u8>().add(128).add(192 * n).cast() }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x80..0x8c - DMA_IN_LINK_CH%s_REG."]
    #[inline(always)]
    pub fn in_link_ch_iter(&self) -> impl Iterator<Item = &InLinkCh> {
        (0..3).map(move |n| unsafe { &*core::ptr::from_ref(self).cast::<u8>().add(128).add(192 * n).cast() })
    }
    #[doc = "0x84 - DMA_IN_STATE_CH0_REG."]
    #[inline(always)]
    pub const fn in_state_ch0(&self) -> &InStateCh0 {
        &self.in_state_ch0
    }
    #[doc = "0x88 - DMA_IN_SUC_EOF_DES_ADDR_CH0_REG."]
    #[inline(always)]
    pub const fn in_suc_eof_des_addr_ch0(&self) -> &InSucEofDesAddrCh0 {
        &self.in_suc_eof_des_addr_ch0
    }
    #[doc = "0x8c - DMA_IN_ERR_EOF_DES_ADDR_CH0_REG."]
    #[inline(always)]
    pub const fn in_err_eof_des_addr_ch0(&self) -> &InErrEofDesAddrCh0 {
        &self.in_err_eof_des_addr_ch0
    }
    #[doc = "0x90 - DMA_IN_DSCR_CH0_REG."]
    #[inline(always)]
    pub const fn in_dscr_ch0(&self) -> &InDscrCh0 {
        &self.in_dscr_ch0
    }
    #[doc = "0x94..0xa0 - DMA_IN_DSCR_BF%s_CH%s_REG."]
    #[inline(always)]
    pub const fn in_dscr_bf0_ch(&self, n: usize) -> &InDscrBf0Ch {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { &*core::ptr::from_ref(self).cast::<u8>().add(148).add(192 * n).cast() }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x94..0xa0 - DMA_IN_DSCR_BF%s_CH%s_REG."]
    #[inline(always)]
    pub fn in_dscr_bf0_ch_iter(&self) -> impl Iterator<Item = &InDscrBf0Ch> {
        (0..3).map(move |n| unsafe { &*core::ptr::from_ref(self).cast::<u8>().add(148).add(192 * n).cast() })
    }
    #[doc = "0x98 - DMA_IN_DSCR_BF1_CH0_REG."]
    #[inline(always)]
    pub const fn in_dscr_bf1_ch0(&self) -> &InDscrBf1Ch0 {
        &self.in_dscr_bf1_ch0
    }
    #[doc = "0x9c..0xa8 - DMA_IN_PRI_CH%s_REG."]
    #[inline(always)]
    pub const fn in_pri_ch(&self, n: usize) -> &InPriCh {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { &*core::ptr::from_ref(self).cast::<u8>().add(156).add(192 * n).cast() }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x9c..0xa8 - DMA_IN_PRI_CH%s_REG."]
    #[inline(always)]
    pub fn in_pri_ch_iter(&self) -> impl Iterator<Item = &InPriCh> {
        (0..3).map(move |n| unsafe { &*core::ptr::from_ref(self).cast::<u8>().add(156).add(192 * n).cast() })
    }
    #[doc = "0xa0..0xac - DMA_IN_PERI_SEL_CH%s_REG."]
    #[inline(always)]
    pub const fn in_peri_sel_ch(&self, n: usize) -> &InPeriSelCh {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { &*core::ptr::from_ref(self).cast::<u8>().add(160).add(192 * n).cast() }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0xa0..0xac - DMA_IN_PERI_SEL_CH%s_REG."]
    #[inline(always)]
    pub fn in_peri_sel_ch_iter(&self) -> impl Iterator<Item = &InPeriSelCh> {
        (0..3).map(move |n| unsafe { &*core::ptr::from_ref(self).cast::<u8>().add(160).add(192 * n).cast() })
    }
    #[doc = "0xd0..0xdc - DMA_OUT_CONF%s_CH%s_REG."]
    #[inline(always)]
    pub const fn out_conf0_ch(&self, n: usize) -> &OutConf0Ch {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { &*core::ptr::from_ref(self).cast::<u8>().add(208).add(192 * n).cast() }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0xd0..0xdc - DMA_OUT_CONF%s_CH%s_REG."]
    #[inline(always)]
    pub fn out_conf0_ch_iter(&self) -> impl Iterator<Item = &OutConf0Ch> {
        (0..3).map(move |n| unsafe { &*core::ptr::from_ref(self).cast::<u8>().add(208).add(192 * n).cast() })
    }
    #[doc = "0xd4..0xe0 - DMA_OUT_CONF1_CH%s_REG."]
    #[inline(always)]
    pub const fn out_conf1_ch(&self, n: usize) -> &OutConf1Ch {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { &*core::ptr::from_ref(self).cast::<u8>().add(212).add(192 * n).cast() }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0xd4..0xe0 - DMA_OUT_CONF1_CH%s_REG."]
    #[inline(always)]
    pub fn out_conf1_ch_iter(&self) -> impl Iterator<Item = &OutConf1Ch> {
        (0..3).map(move |n| unsafe { &*core::ptr::from_ref(self).cast::<u8>().add(212).add(192 * n).cast() })
    }
    #[doc = "0xd8 - DMA_OUTFIFO_STATUS_CH0_REG."]
    #[inline(always)]
    pub const fn outfifo_status_ch0(&self) -> &OutfifoStatusCh0 {
        &self.outfifo_status_ch0
    }
    #[doc = "0xdc - DMA_OUT_PUSH_CH0_REG."]
    #[inline(always)]
    pub const fn out_push_ch0(&self) -> &OutPushCh0 {
        &self.out_push_ch0
    }
    #[doc = "0xe0..0xec - DMA_OUT_LINK_CH%s_REG."]
    #[inline(always)]
    pub const fn out_link_ch(&self, n: usize) -> &OutLinkCh {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { &*core::ptr::from_ref(self).cast::<u8>().add(224).add(192 * n).cast() }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0xe0..0xec - DMA_OUT_LINK_CH%s_REG."]
    #[inline(always)]
    pub fn out_link_ch_iter(&self) -> impl Iterator<Item = &OutLinkCh> {
        (0..3).map(move |n| unsafe { &*core::ptr::from_ref(self).cast::<u8>().add(224).add(192 * n).cast() })
    }
    #[doc = "0xe4 - DMA_OUT_STATE_CH0_REG."]
    #[inline(always)]
    pub const fn out_state_ch0(&self) -> &OutStateCh0 {
        &self.out_state_ch0
    }
    #[doc = "0xe8..0xf4 - DMA_OUT_EOF_DES_ADDR_CH%s_REG."]
    #[inline(always)]
    pub const fn out_eof_des_addr_ch(&self, n: usize) -> &OutEofDesAddrCh {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { &*core::ptr::from_ref(self).cast::<u8>().add(232).add(192 * n).cast() }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0xe8..0xf4 - DMA_OUT_EOF_DES_ADDR_CH%s_REG."]
    #[inline(always)]
    pub fn out_eof_des_addr_ch_iter(&self) -> impl Iterator<Item = &OutEofDesAddrCh> {
        (0..3).map(move |n| unsafe { &*core::ptr::from_ref(self).cast::<u8>().add(232).add(192 * n).cast() })
    }
    #[doc = "0xec - DMA_OUT_EOF_BFR_DES_ADDR_CH0_REG."]
    #[inline(always)]
    pub const fn out_eof_bfr_des_addr_ch0(&self) -> &OutEofBfrDesAddrCh0 {
        &self.out_eof_bfr_des_addr_ch0
    }
    #[doc = "0xf0 - DMA_OUT_DSCR_CH0_REG."]
    #[inline(always)]
    pub const fn out_dscr_ch0(&self) -> &OutDscrCh0 {
        &self.out_dscr_ch0
    }
    #[doc = "0xf4 - DMA_OUT_DSCR_BF0_CH0_REG."]
    #[inline(always)]
    pub const fn out_dscr_bf0_ch0(&self) -> &OutDscrBf0Ch0 {
        &self.out_dscr_bf0_ch0
    }
    #[doc = "0xf8 - DMA_OUT_DSCR_BF1_CH0_REG."]
    #[inline(always)]
    pub const fn out_dscr_bf1_ch0(&self) -> &OutDscrBf1Ch0 {
        &self.out_dscr_bf1_ch0
    }
    #[doc = "0xfc..0x108 - DMA_OUT_PRI_CH%s_REG."]
    #[inline(always)]
    pub const fn out_pri_ch(&self, n: usize) -> &OutPriCh {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { &*core::ptr::from_ref(self).cast::<u8>().add(252).add(192 * n).cast() }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0xfc..0x108 - DMA_OUT_PRI_CH%s_REG."]
    #[inline(always)]
    pub fn out_pri_ch_iter(&self) -> impl Iterator<Item = &OutPriCh> {
        (0..3).map(move |n| unsafe { &*core::ptr::from_ref(self).cast::<u8>().add(252).add(192 * n).cast() })
    }
    #[doc = "0x100..0x10c - DMA_OUT_PERI_SEL_CH%s_REG."]
    #[inline(always)]
    pub const fn out_peri_sel_ch(&self, n: usize) -> &OutPeriSelCh {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { &*core::ptr::from_ref(self).cast::<u8>().add(256).add(192 * n).cast() }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x100..0x10c - DMA_OUT_PERI_SEL_CH%s_REG."]
    #[inline(always)]
    pub fn out_peri_sel_ch_iter(&self) -> impl Iterator<Item = &OutPeriSelCh> {
        (0..3).map(move |n| unsafe { &*core::ptr::from_ref(self).cast::<u8>().add(256).add(192 * n).cast() })
    }
    #[doc = "0x134 - DMA_IN_CONF1_CH1_REG."]
    #[inline(always)]
    pub const fn in_conf1_ch1(&self) -> &InConf1Ch1 {
        &self.in_conf1_ch1
    }
    #[doc = "0x138 - DMA_INFIFO_STATUS_CH1_REG."]
    #[inline(always)]
    pub const fn infifo_status_ch1(&self) -> &InfifoStatusCh1 {
        &self.infifo_status_ch1
    }
    #[doc = "0x13c - DMA_IN_POP_CH1_REG."]
    #[inline(always)]
    pub const fn in_pop_ch1(&self) -> &InPopCh1 {
        &self.in_pop_ch1
    }
    #[doc = "0x144 - DMA_IN_STATE_CH1_REG."]
    #[inline(always)]
    pub const fn in_state_ch1(&self) -> &InStateCh1 {
        &self.in_state_ch1
    }
    #[doc = "0x148 - DMA_IN_SUC_EOF_DES_ADDR_CH1_REG."]
    #[inline(always)]
    pub const fn in_suc_eof_des_addr_ch1(&self) -> &InSucEofDesAddrCh1 {
        &self.in_suc_eof_des_addr_ch1
    }
    #[doc = "0x14c - DMA_IN_ERR_EOF_DES_ADDR_CH1_REG."]
    #[inline(always)]
    pub const fn in_err_eof_des_addr_ch1(&self) -> &InErrEofDesAddrCh1 {
        &self.in_err_eof_des_addr_ch1
    }
    #[doc = "0x150 - DMA_IN_DSCR_CH1_REG."]
    #[inline(always)]
    pub const fn in_dscr_ch1(&self) -> &InDscrCh1 {
        &self.in_dscr_ch1
    }
    #[doc = "0x158 - DMA_IN_DSCR_BF1_CH1_REG."]
    #[inline(always)]
    pub const fn in_dscr_bf1_ch1(&self) -> &InDscrBf1Ch1 {
        &self.in_dscr_bf1_ch1
    }
    #[doc = "0x198 - DMA_OUTFIFO_STATUS_CH1_REG."]
    #[inline(always)]
    pub const fn outfifo_status_ch1(&self) -> &OutfifoStatusCh1 {
        &self.outfifo_status_ch1
    }
    #[doc = "0x19c - DMA_OUT_PUSH_CH1_REG."]
    #[inline(always)]
    pub const fn out_push_ch1(&self) -> &OutPushCh1 {
        &self.out_push_ch1
    }
    #[doc = "0x1a4 - DMA_OUT_STATE_CH1_REG."]
    #[inline(always)]
    pub const fn out_state_ch1(&self) -> &OutStateCh1 {
        &self.out_state_ch1
    }
    #[doc = "0x1ac - DMA_OUT_EOF_BFR_DES_ADDR_CH1_REG."]
    #[inline(always)]
    pub const fn out_eof_bfr_des_addr_ch1(&self) -> &OutEofBfrDesAddrCh1 {
        &self.out_eof_bfr_des_addr_ch1
    }
    #[doc = "0x1b0 - DMA_OUT_DSCR_CH1_REG."]
    #[inline(always)]
    pub const fn out_dscr_ch1(&self) -> &OutDscrCh1 {
        &self.out_dscr_ch1
    }
    #[doc = "0x1b4 - DMA_OUT_DSCR_BF0_CH1_REG."]
    #[inline(always)]
    pub const fn out_dscr_bf0_ch1(&self) -> &OutDscrBf0Ch1 {
        &self.out_dscr_bf0_ch1
    }
    #[doc = "0x1b8 - DMA_OUT_DSCR_BF1_CH1_REG."]
    #[inline(always)]
    pub const fn out_dscr_bf1_ch1(&self) -> &OutDscrBf1Ch1 {
        &self.out_dscr_bf1_ch1
    }
    #[doc = "0x1f4 - DMA_IN_CONF1_CH2_REG."]
    #[inline(always)]
    pub const fn in_conf1_ch2(&self) -> &InConf1Ch2 {
        &self.in_conf1_ch2
    }
    #[doc = "0x1f8 - DMA_INFIFO_STATUS_CH2_REG."]
    #[inline(always)]
    pub const fn infifo_status_ch2(&self) -> &InfifoStatusCh2 {
        &self.infifo_status_ch2
    }
    #[doc = "0x1fc - DMA_IN_POP_CH2_REG."]
    #[inline(always)]
    pub const fn in_pop_ch2(&self) -> &InPopCh2 {
        &self.in_pop_ch2
    }
    #[doc = "0x204 - DMA_IN_STATE_CH2_REG."]
    #[inline(always)]
    pub const fn in_state_ch2(&self) -> &InStateCh2 {
        &self.in_state_ch2
    }
    #[doc = "0x208 - DMA_IN_SUC_EOF_DES_ADDR_CH2_REG."]
    #[inline(always)]
    pub const fn in_suc_eof_des_addr_ch2(&self) -> &InSucEofDesAddrCh2 {
        &self.in_suc_eof_des_addr_ch2
    }
    #[doc = "0x20c - DMA_IN_ERR_EOF_DES_ADDR_CH2_REG."]
    #[inline(always)]
    pub const fn in_err_eof_des_addr_ch2(&self) -> &InErrEofDesAddrCh2 {
        &self.in_err_eof_des_addr_ch2
    }
    #[doc = "0x210 - DMA_IN_DSCR_CH2_REG."]
    #[inline(always)]
    pub const fn in_dscr_ch2(&self) -> &InDscrCh2 {
        &self.in_dscr_ch2
    }
    #[doc = "0x218 - DMA_IN_DSCR_BF1_CH2_REG."]
    #[inline(always)]
    pub const fn in_dscr_bf1_ch2(&self) -> &InDscrBf1Ch2 {
        &self.in_dscr_bf1_ch2
    }
    #[doc = "0x258 - DMA_OUTFIFO_STATUS_CH2_REG."]
    #[inline(always)]
    pub const fn outfifo_status_ch2(&self) -> &OutfifoStatusCh2 {
        &self.outfifo_status_ch2
    }
    #[doc = "0x25c - DMA_OUT_PUSH_CH2_REG."]
    #[inline(always)]
    pub const fn out_push_ch2(&self) -> &OutPushCh2 {
        &self.out_push_ch2
    }
    #[doc = "0x264 - DMA_OUT_STATE_CH2_REG."]
    #[inline(always)]
    pub const fn out_state_ch2(&self) -> &OutStateCh2 {
        &self.out_state_ch2
    }
    #[doc = "0x26c - DMA_OUT_EOF_BFR_DES_ADDR_CH2_REG."]
    #[inline(always)]
    pub const fn out_eof_bfr_des_addr_ch2(&self) -> &OutEofBfrDesAddrCh2 {
        &self.out_eof_bfr_des_addr_ch2
    }
    #[doc = "0x270 - DMA_OUT_DSCR_CH2_REG."]
    #[inline(always)]
    pub const fn out_dscr_ch2(&self) -> &OutDscrCh2 {
        &self.out_dscr_ch2
    }
    #[doc = "0x274 - DMA_OUT_DSCR_BF0_CH2_REG."]
    #[inline(always)]
    pub const fn out_dscr_bf0_ch2(&self) -> &OutDscrBf0Ch2 {
        &self.out_dscr_bf0_ch2
    }
    #[doc = "0x278 - DMA_OUT_DSCR_BF1_CH2_REG."]
    #[inline(always)]
    pub const fn out_dscr_bf1_ch2(&self) -> &OutDscrBf1Ch2 {
        &self.out_dscr_bf1_ch2
    }
}
#[doc = "INT_RAW_CH (rw) register accessor: DMA_INT_RAW_CH%s_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`int_raw_ch::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`int_raw_ch::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@int_raw_ch`] module"]
#[doc(alias = "INT_RAW_CH")]
pub type IntRawCh = crate::Reg<int_raw_ch::IntRawChSpec>;
#[doc = "DMA_INT_RAW_CH%s_REG."]
pub mod int_raw_ch;
#[doc = "INT_ST_CH0 (r) register accessor: DMA_INT_ST_CH0_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`int_st_ch0::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@int_st_ch0`] module"]
#[doc(alias = "INT_ST_CH0")]
pub type IntStCh0 = crate::Reg<int_st_ch0::IntStCh0Spec>;
#[doc = "DMA_INT_ST_CH0_REG."]
pub mod int_st_ch0;
#[doc = "INT_ENA_CH (rw) register accessor: DMA_INT_ENA_CH%s_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`int_ena_ch::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`int_ena_ch::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@int_ena_ch`] module"]
#[doc(alias = "INT_ENA_CH")]
pub type IntEnaCh = crate::Reg<int_ena_ch::IntEnaChSpec>;
#[doc = "DMA_INT_ENA_CH%s_REG."]
pub mod int_ena_ch;
#[doc = "INT_CLR_CH (w) register accessor: DMA_INT_CLR_CH%s_REG.\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`int_clr_ch::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@int_clr_ch`] module"]
#[doc(alias = "INT_CLR_CH")]
pub type IntClrCh = crate::Reg<int_clr_ch::IntClrChSpec>;
#[doc = "DMA_INT_CLR_CH%s_REG."]
pub mod int_clr_ch;
#[doc = "INT_ST_CH1 (r) register accessor: DMA_INT_ST_CH1_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`int_st_ch1::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@int_st_ch1`] module"]
#[doc(alias = "INT_ST_CH1")]
pub type IntStCh1 = crate::Reg<int_st_ch1::IntStCh1Spec>;
#[doc = "DMA_INT_ST_CH1_REG."]
pub mod int_st_ch1;
#[doc = "INT_ST_CH2 (r) register accessor: DMA_INT_ST_CH2_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`int_st_ch2::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@int_st_ch2`] module"]
#[doc(alias = "INT_ST_CH2")]
pub type IntStCh2 = crate::Reg<int_st_ch2::IntStCh2Spec>;
#[doc = "DMA_INT_ST_CH2_REG."]
pub mod int_st_ch2;
#[doc = "AHB_TEST (rw) register accessor: DMA_AHB_TEST_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`ahb_test::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ahb_test::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ahb_test`] module"]
#[doc(alias = "AHB_TEST")]
pub type AhbTest = crate::Reg<ahb_test::AhbTestSpec>;
#[doc = "DMA_AHB_TEST_REG."]
pub mod ahb_test;
#[doc = "MISC_CONF (rw) register accessor: DMA_MISC_CONF_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`misc_conf::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`misc_conf::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@misc_conf`] module"]
#[doc(alias = "MISC_CONF")]
pub type MiscConf = crate::Reg<misc_conf::MiscConfSpec>;
#[doc = "DMA_MISC_CONF_REG."]
pub mod misc_conf;
#[doc = "DATE (rw) register accessor: DMA_DATE_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`date::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`date::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@date`] module"]
#[doc(alias = "DATE")]
pub type Date = crate::Reg<date::DateSpec>;
#[doc = "DMA_DATE_REG."]
pub mod date;
#[doc = "IN_CONF0_CH (rw) register accessor: DMA_IN_CONF%s_CH%s_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`in_conf0_ch::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`in_conf0_ch::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@in_conf0_ch`] module"]
#[doc(alias = "IN_CONF0_CH")]
pub type InConf0Ch = crate::Reg<in_conf0_ch::InConf0ChSpec>;
#[doc = "DMA_IN_CONF%s_CH%s_REG."]
pub mod in_conf0_ch;
#[doc = "IN_CONF1_CH0 (rw) register accessor: DMA_IN_CONF1_CH0_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`in_conf1_ch0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`in_conf1_ch0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@in_conf1_ch0`] module"]
#[doc(alias = "IN_CONF1_CH0")]
pub type InConf1Ch0 = crate::Reg<in_conf1_ch0::InConf1Ch0Spec>;
#[doc = "DMA_IN_CONF1_CH0_REG."]
pub mod in_conf1_ch0;
#[doc = "INFIFO_STATUS_CH0 (r) register accessor: DMA_INFIFO_STATUS_CH0_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`infifo_status_ch0::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@infifo_status_ch0`] module"]
#[doc(alias = "INFIFO_STATUS_CH0")]
pub type InfifoStatusCh0 = crate::Reg<infifo_status_ch0::InfifoStatusCh0Spec>;
#[doc = "DMA_INFIFO_STATUS_CH0_REG."]
pub mod infifo_status_ch0;
#[doc = "IN_POP_CH0 (rw) register accessor: DMA_IN_POP_CH0_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`in_pop_ch0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`in_pop_ch0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@in_pop_ch0`] module"]
#[doc(alias = "IN_POP_CH0")]
pub type InPopCh0 = crate::Reg<in_pop_ch0::InPopCh0Spec>;
#[doc = "DMA_IN_POP_CH0_REG."]
pub mod in_pop_ch0;
#[doc = "IN_LINK_CH (rw) register accessor: DMA_IN_LINK_CH%s_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`in_link_ch::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`in_link_ch::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@in_link_ch`] module"]
#[doc(alias = "IN_LINK_CH")]
pub type InLinkCh = crate::Reg<in_link_ch::InLinkChSpec>;
#[doc = "DMA_IN_LINK_CH%s_REG."]
pub mod in_link_ch;
#[doc = "IN_STATE_CH0 (r) register accessor: DMA_IN_STATE_CH0_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`in_state_ch0::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@in_state_ch0`] module"]
#[doc(alias = "IN_STATE_CH0")]
pub type InStateCh0 = crate::Reg<in_state_ch0::InStateCh0Spec>;
#[doc = "DMA_IN_STATE_CH0_REG."]
pub mod in_state_ch0;
#[doc = "IN_SUC_EOF_DES_ADDR_CH0 (r) register accessor: DMA_IN_SUC_EOF_DES_ADDR_CH0_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`in_suc_eof_des_addr_ch0::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@in_suc_eof_des_addr_ch0`] module"]
#[doc(alias = "IN_SUC_EOF_DES_ADDR_CH0")]
pub type InSucEofDesAddrCh0 = crate::Reg<in_suc_eof_des_addr_ch0::InSucEofDesAddrCh0Spec>;
#[doc = "DMA_IN_SUC_EOF_DES_ADDR_CH0_REG."]
pub mod in_suc_eof_des_addr_ch0;
#[doc = "IN_ERR_EOF_DES_ADDR_CH0 (r) register accessor: DMA_IN_ERR_EOF_DES_ADDR_CH0_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`in_err_eof_des_addr_ch0::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@in_err_eof_des_addr_ch0`] module"]
#[doc(alias = "IN_ERR_EOF_DES_ADDR_CH0")]
pub type InErrEofDesAddrCh0 = crate::Reg<in_err_eof_des_addr_ch0::InErrEofDesAddrCh0Spec>;
#[doc = "DMA_IN_ERR_EOF_DES_ADDR_CH0_REG."]
pub mod in_err_eof_des_addr_ch0;
#[doc = "IN_DSCR_CH0 (r) register accessor: DMA_IN_DSCR_CH0_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`in_dscr_ch0::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@in_dscr_ch0`] module"]
#[doc(alias = "IN_DSCR_CH0")]
pub type InDscrCh0 = crate::Reg<in_dscr_ch0::InDscrCh0Spec>;
#[doc = "DMA_IN_DSCR_CH0_REG."]
pub mod in_dscr_ch0;
#[doc = "IN_DSCR_BF0_CH (r) register accessor: DMA_IN_DSCR_BF%s_CH%s_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`in_dscr_bf0_ch::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@in_dscr_bf0_ch`] module"]
#[doc(alias = "IN_DSCR_BF0_CH")]
pub type InDscrBf0Ch = crate::Reg<in_dscr_bf0_ch::InDscrBf0ChSpec>;
#[doc = "DMA_IN_DSCR_BF%s_CH%s_REG."]
pub mod in_dscr_bf0_ch;
#[doc = "IN_DSCR_BF1_CH0 (r) register accessor: DMA_IN_DSCR_BF1_CH0_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`in_dscr_bf1_ch0::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@in_dscr_bf1_ch0`] module"]
#[doc(alias = "IN_DSCR_BF1_CH0")]
pub type InDscrBf1Ch0 = crate::Reg<in_dscr_bf1_ch0::InDscrBf1Ch0Spec>;
#[doc = "DMA_IN_DSCR_BF1_CH0_REG."]
pub mod in_dscr_bf1_ch0;
#[doc = "IN_PRI_CH (rw) register accessor: DMA_IN_PRI_CH%s_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`in_pri_ch::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`in_pri_ch::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@in_pri_ch`] module"]
#[doc(alias = "IN_PRI_CH")]
pub type InPriCh = crate::Reg<in_pri_ch::InPriChSpec>;
#[doc = "DMA_IN_PRI_CH%s_REG."]
pub mod in_pri_ch;
#[doc = "IN_PERI_SEL_CH (rw) register accessor: DMA_IN_PERI_SEL_CH%s_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`in_peri_sel_ch::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`in_peri_sel_ch::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@in_peri_sel_ch`] module"]
#[doc(alias = "IN_PERI_SEL_CH")]
pub type InPeriSelCh = crate::Reg<in_peri_sel_ch::InPeriSelChSpec>;
#[doc = "DMA_IN_PERI_SEL_CH%s_REG."]
pub mod in_peri_sel_ch;
#[doc = "OUT_CONF0_CH (rw) register accessor: DMA_OUT_CONF%s_CH%s_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`out_conf0_ch::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`out_conf0_ch::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@out_conf0_ch`] module"]
#[doc(alias = "OUT_CONF0_CH")]
pub type OutConf0Ch = crate::Reg<out_conf0_ch::OutConf0ChSpec>;
#[doc = "DMA_OUT_CONF%s_CH%s_REG."]
pub mod out_conf0_ch;
#[doc = "OUT_CONF1_CH (rw) register accessor: DMA_OUT_CONF1_CH%s_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`out_conf1_ch::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`out_conf1_ch::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@out_conf1_ch`] module"]
#[doc(alias = "OUT_CONF1_CH")]
pub type OutConf1Ch = crate::Reg<out_conf1_ch::OutConf1ChSpec>;
#[doc = "DMA_OUT_CONF1_CH%s_REG."]
pub mod out_conf1_ch;
#[doc = "OUTFIFO_STATUS_CH0 (r) register accessor: DMA_OUTFIFO_STATUS_CH0_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`outfifo_status_ch0::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@outfifo_status_ch0`] module"]
#[doc(alias = "OUTFIFO_STATUS_CH0")]
pub type OutfifoStatusCh0 = crate::Reg<outfifo_status_ch0::OutfifoStatusCh0Spec>;
#[doc = "DMA_OUTFIFO_STATUS_CH0_REG."]
pub mod outfifo_status_ch0;
#[doc = "OUT_PUSH_CH0 (rw) register accessor: DMA_OUT_PUSH_CH0_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`out_push_ch0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`out_push_ch0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@out_push_ch0`] module"]
#[doc(alias = "OUT_PUSH_CH0")]
pub type OutPushCh0 = crate::Reg<out_push_ch0::OutPushCh0Spec>;
#[doc = "DMA_OUT_PUSH_CH0_REG."]
pub mod out_push_ch0;
#[doc = "OUT_LINK_CH (rw) register accessor: DMA_OUT_LINK_CH%s_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`out_link_ch::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`out_link_ch::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@out_link_ch`] module"]
#[doc(alias = "OUT_LINK_CH")]
pub type OutLinkCh = crate::Reg<out_link_ch::OutLinkChSpec>;
#[doc = "DMA_OUT_LINK_CH%s_REG."]
pub mod out_link_ch;
#[doc = "OUT_STATE_CH0 (r) register accessor: DMA_OUT_STATE_CH0_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`out_state_ch0::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@out_state_ch0`] module"]
#[doc(alias = "OUT_STATE_CH0")]
pub type OutStateCh0 = crate::Reg<out_state_ch0::OutStateCh0Spec>;
#[doc = "DMA_OUT_STATE_CH0_REG."]
pub mod out_state_ch0;
#[doc = "OUT_EOF_DES_ADDR_CH (r) register accessor: DMA_OUT_EOF_DES_ADDR_CH%s_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`out_eof_des_addr_ch::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@out_eof_des_addr_ch`] module"]
#[doc(alias = "OUT_EOF_DES_ADDR_CH")]
pub type OutEofDesAddrCh = crate::Reg<out_eof_des_addr_ch::OutEofDesAddrChSpec>;
#[doc = "DMA_OUT_EOF_DES_ADDR_CH%s_REG."]
pub mod out_eof_des_addr_ch;
#[doc = "OUT_EOF_BFR_DES_ADDR_CH0 (r) register accessor: DMA_OUT_EOF_BFR_DES_ADDR_CH0_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`out_eof_bfr_des_addr_ch0::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@out_eof_bfr_des_addr_ch0`] module"]
#[doc(alias = "OUT_EOF_BFR_DES_ADDR_CH0")]
pub type OutEofBfrDesAddrCh0 = crate::Reg<out_eof_bfr_des_addr_ch0::OutEofBfrDesAddrCh0Spec>;
#[doc = "DMA_OUT_EOF_BFR_DES_ADDR_CH0_REG."]
pub mod out_eof_bfr_des_addr_ch0;
#[doc = "OUT_DSCR_CH0 (r) register accessor: DMA_OUT_DSCR_CH0_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`out_dscr_ch0::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@out_dscr_ch0`] module"]
#[doc(alias = "OUT_DSCR_CH0")]
pub type OutDscrCh0 = crate::Reg<out_dscr_ch0::OutDscrCh0Spec>;
#[doc = "DMA_OUT_DSCR_CH0_REG."]
pub mod out_dscr_ch0;
#[doc = "OUT_DSCR_BF0_CH0 (r) register accessor: DMA_OUT_DSCR_BF0_CH0_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`out_dscr_bf0_ch0::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@out_dscr_bf0_ch0`] module"]
#[doc(alias = "OUT_DSCR_BF0_CH0")]
pub type OutDscrBf0Ch0 = crate::Reg<out_dscr_bf0_ch0::OutDscrBf0Ch0Spec>;
#[doc = "DMA_OUT_DSCR_BF0_CH0_REG."]
pub mod out_dscr_bf0_ch0;
#[doc = "OUT_DSCR_BF1_CH0 (r) register accessor: DMA_OUT_DSCR_BF1_CH0_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`out_dscr_bf1_ch0::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@out_dscr_bf1_ch0`] module"]
#[doc(alias = "OUT_DSCR_BF1_CH0")]
pub type OutDscrBf1Ch0 = crate::Reg<out_dscr_bf1_ch0::OutDscrBf1Ch0Spec>;
#[doc = "DMA_OUT_DSCR_BF1_CH0_REG."]
pub mod out_dscr_bf1_ch0;
#[doc = "OUT_PRI_CH (rw) register accessor: DMA_OUT_PRI_CH%s_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`out_pri_ch::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`out_pri_ch::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@out_pri_ch`] module"]
#[doc(alias = "OUT_PRI_CH")]
pub type OutPriCh = crate::Reg<out_pri_ch::OutPriChSpec>;
#[doc = "DMA_OUT_PRI_CH%s_REG."]
pub mod out_pri_ch;
#[doc = "OUT_PERI_SEL_CH (rw) register accessor: DMA_OUT_PERI_SEL_CH%s_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`out_peri_sel_ch::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`out_peri_sel_ch::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@out_peri_sel_ch`] module"]
#[doc(alias = "OUT_PERI_SEL_CH")]
pub type OutPeriSelCh = crate::Reg<out_peri_sel_ch::OutPeriSelChSpec>;
#[doc = "DMA_OUT_PERI_SEL_CH%s_REG."]
pub mod out_peri_sel_ch;
#[doc = "IN_CONF1_CH1 (rw) register accessor: DMA_IN_CONF1_CH1_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`in_conf1_ch1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`in_conf1_ch1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@in_conf1_ch1`] module"]
#[doc(alias = "IN_CONF1_CH1")]
pub type InConf1Ch1 = crate::Reg<in_conf1_ch1::InConf1Ch1Spec>;
#[doc = "DMA_IN_CONF1_CH1_REG."]
pub mod in_conf1_ch1;
#[doc = "INFIFO_STATUS_CH1 (r) register accessor: DMA_INFIFO_STATUS_CH1_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`infifo_status_ch1::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@infifo_status_ch1`] module"]
#[doc(alias = "INFIFO_STATUS_CH1")]
pub type InfifoStatusCh1 = crate::Reg<infifo_status_ch1::InfifoStatusCh1Spec>;
#[doc = "DMA_INFIFO_STATUS_CH1_REG."]
pub mod infifo_status_ch1;
#[doc = "IN_POP_CH1 (rw) register accessor: DMA_IN_POP_CH1_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`in_pop_ch1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`in_pop_ch1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@in_pop_ch1`] module"]
#[doc(alias = "IN_POP_CH1")]
pub type InPopCh1 = crate::Reg<in_pop_ch1::InPopCh1Spec>;
#[doc = "DMA_IN_POP_CH1_REG."]
pub mod in_pop_ch1;
#[doc = "IN_STATE_CH1 (r) register accessor: DMA_IN_STATE_CH1_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`in_state_ch1::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@in_state_ch1`] module"]
#[doc(alias = "IN_STATE_CH1")]
pub type InStateCh1 = crate::Reg<in_state_ch1::InStateCh1Spec>;
#[doc = "DMA_IN_STATE_CH1_REG."]
pub mod in_state_ch1;
#[doc = "IN_SUC_EOF_DES_ADDR_CH1 (r) register accessor: DMA_IN_SUC_EOF_DES_ADDR_CH1_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`in_suc_eof_des_addr_ch1::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@in_suc_eof_des_addr_ch1`] module"]
#[doc(alias = "IN_SUC_EOF_DES_ADDR_CH1")]
pub type InSucEofDesAddrCh1 = crate::Reg<in_suc_eof_des_addr_ch1::InSucEofDesAddrCh1Spec>;
#[doc = "DMA_IN_SUC_EOF_DES_ADDR_CH1_REG."]
pub mod in_suc_eof_des_addr_ch1;
#[doc = "IN_ERR_EOF_DES_ADDR_CH1 (r) register accessor: DMA_IN_ERR_EOF_DES_ADDR_CH1_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`in_err_eof_des_addr_ch1::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@in_err_eof_des_addr_ch1`] module"]
#[doc(alias = "IN_ERR_EOF_DES_ADDR_CH1")]
pub type InErrEofDesAddrCh1 = crate::Reg<in_err_eof_des_addr_ch1::InErrEofDesAddrCh1Spec>;
#[doc = "DMA_IN_ERR_EOF_DES_ADDR_CH1_REG."]
pub mod in_err_eof_des_addr_ch1;
#[doc = "IN_DSCR_CH1 (r) register accessor: DMA_IN_DSCR_CH1_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`in_dscr_ch1::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@in_dscr_ch1`] module"]
#[doc(alias = "IN_DSCR_CH1")]
pub type InDscrCh1 = crate::Reg<in_dscr_ch1::InDscrCh1Spec>;
#[doc = "DMA_IN_DSCR_CH1_REG."]
pub mod in_dscr_ch1;
#[doc = "IN_DSCR_BF1_CH1 (r) register accessor: DMA_IN_DSCR_BF1_CH1_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`in_dscr_bf1_ch1::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@in_dscr_bf1_ch1`] module"]
#[doc(alias = "IN_DSCR_BF1_CH1")]
pub type InDscrBf1Ch1 = crate::Reg<in_dscr_bf1_ch1::InDscrBf1Ch1Spec>;
#[doc = "DMA_IN_DSCR_BF1_CH1_REG."]
pub mod in_dscr_bf1_ch1;
#[doc = "OUTFIFO_STATUS_CH1 (r) register accessor: DMA_OUTFIFO_STATUS_CH1_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`outfifo_status_ch1::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@outfifo_status_ch1`] module"]
#[doc(alias = "OUTFIFO_STATUS_CH1")]
pub type OutfifoStatusCh1 = crate::Reg<outfifo_status_ch1::OutfifoStatusCh1Spec>;
#[doc = "DMA_OUTFIFO_STATUS_CH1_REG."]
pub mod outfifo_status_ch1;
#[doc = "OUT_PUSH_CH1 (rw) register accessor: DMA_OUT_PUSH_CH1_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`out_push_ch1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`out_push_ch1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@out_push_ch1`] module"]
#[doc(alias = "OUT_PUSH_CH1")]
pub type OutPushCh1 = crate::Reg<out_push_ch1::OutPushCh1Spec>;
#[doc = "DMA_OUT_PUSH_CH1_REG."]
pub mod out_push_ch1;
#[doc = "OUT_STATE_CH1 (r) register accessor: DMA_OUT_STATE_CH1_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`out_state_ch1::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@out_state_ch1`] module"]
#[doc(alias = "OUT_STATE_CH1")]
pub type OutStateCh1 = crate::Reg<out_state_ch1::OutStateCh1Spec>;
#[doc = "DMA_OUT_STATE_CH1_REG."]
pub mod out_state_ch1;
#[doc = "OUT_EOF_BFR_DES_ADDR_CH1 (r) register accessor: DMA_OUT_EOF_BFR_DES_ADDR_CH1_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`out_eof_bfr_des_addr_ch1::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@out_eof_bfr_des_addr_ch1`] module"]
#[doc(alias = "OUT_EOF_BFR_DES_ADDR_CH1")]
pub type OutEofBfrDesAddrCh1 = crate::Reg<out_eof_bfr_des_addr_ch1::OutEofBfrDesAddrCh1Spec>;
#[doc = "DMA_OUT_EOF_BFR_DES_ADDR_CH1_REG."]
pub mod out_eof_bfr_des_addr_ch1;
#[doc = "OUT_DSCR_CH1 (r) register accessor: DMA_OUT_DSCR_CH1_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`out_dscr_ch1::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@out_dscr_ch1`] module"]
#[doc(alias = "OUT_DSCR_CH1")]
pub type OutDscrCh1 = crate::Reg<out_dscr_ch1::OutDscrCh1Spec>;
#[doc = "DMA_OUT_DSCR_CH1_REG."]
pub mod out_dscr_ch1;
#[doc = "OUT_DSCR_BF0_CH1 (r) register accessor: DMA_OUT_DSCR_BF0_CH1_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`out_dscr_bf0_ch1::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@out_dscr_bf0_ch1`] module"]
#[doc(alias = "OUT_DSCR_BF0_CH1")]
pub type OutDscrBf0Ch1 = crate::Reg<out_dscr_bf0_ch1::OutDscrBf0Ch1Spec>;
#[doc = "DMA_OUT_DSCR_BF0_CH1_REG."]
pub mod out_dscr_bf0_ch1;
#[doc = "OUT_DSCR_BF1_CH1 (r) register accessor: DMA_OUT_DSCR_BF1_CH1_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`out_dscr_bf1_ch1::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@out_dscr_bf1_ch1`] module"]
#[doc(alias = "OUT_DSCR_BF1_CH1")]
pub type OutDscrBf1Ch1 = crate::Reg<out_dscr_bf1_ch1::OutDscrBf1Ch1Spec>;
#[doc = "DMA_OUT_DSCR_BF1_CH1_REG."]
pub mod out_dscr_bf1_ch1;
#[doc = "IN_CONF1_CH2 (rw) register accessor: DMA_IN_CONF1_CH2_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`in_conf1_ch2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`in_conf1_ch2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@in_conf1_ch2`] module"]
#[doc(alias = "IN_CONF1_CH2")]
pub type InConf1Ch2 = crate::Reg<in_conf1_ch2::InConf1Ch2Spec>;
#[doc = "DMA_IN_CONF1_CH2_REG."]
pub mod in_conf1_ch2;
#[doc = "INFIFO_STATUS_CH2 (r) register accessor: DMA_INFIFO_STATUS_CH2_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`infifo_status_ch2::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@infifo_status_ch2`] module"]
#[doc(alias = "INFIFO_STATUS_CH2")]
pub type InfifoStatusCh2 = crate::Reg<infifo_status_ch2::InfifoStatusCh2Spec>;
#[doc = "DMA_INFIFO_STATUS_CH2_REG."]
pub mod infifo_status_ch2;
#[doc = "IN_POP_CH2 (rw) register accessor: DMA_IN_POP_CH2_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`in_pop_ch2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`in_pop_ch2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@in_pop_ch2`] module"]
#[doc(alias = "IN_POP_CH2")]
pub type InPopCh2 = crate::Reg<in_pop_ch2::InPopCh2Spec>;
#[doc = "DMA_IN_POP_CH2_REG."]
pub mod in_pop_ch2;
#[doc = "IN_STATE_CH2 (r) register accessor: DMA_IN_STATE_CH2_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`in_state_ch2::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@in_state_ch2`] module"]
#[doc(alias = "IN_STATE_CH2")]
pub type InStateCh2 = crate::Reg<in_state_ch2::InStateCh2Spec>;
#[doc = "DMA_IN_STATE_CH2_REG."]
pub mod in_state_ch2;
#[doc = "IN_SUC_EOF_DES_ADDR_CH2 (r) register accessor: DMA_IN_SUC_EOF_DES_ADDR_CH2_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`in_suc_eof_des_addr_ch2::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@in_suc_eof_des_addr_ch2`] module"]
#[doc(alias = "IN_SUC_EOF_DES_ADDR_CH2")]
pub type InSucEofDesAddrCh2 = crate::Reg<in_suc_eof_des_addr_ch2::InSucEofDesAddrCh2Spec>;
#[doc = "DMA_IN_SUC_EOF_DES_ADDR_CH2_REG."]
pub mod in_suc_eof_des_addr_ch2;
#[doc = "IN_ERR_EOF_DES_ADDR_CH2 (r) register accessor: DMA_IN_ERR_EOF_DES_ADDR_CH2_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`in_err_eof_des_addr_ch2::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@in_err_eof_des_addr_ch2`] module"]
#[doc(alias = "IN_ERR_EOF_DES_ADDR_CH2")]
pub type InErrEofDesAddrCh2 = crate::Reg<in_err_eof_des_addr_ch2::InErrEofDesAddrCh2Spec>;
#[doc = "DMA_IN_ERR_EOF_DES_ADDR_CH2_REG."]
pub mod in_err_eof_des_addr_ch2;
#[doc = "IN_DSCR_CH2 (r) register accessor: DMA_IN_DSCR_CH2_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`in_dscr_ch2::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@in_dscr_ch2`] module"]
#[doc(alias = "IN_DSCR_CH2")]
pub type InDscrCh2 = crate::Reg<in_dscr_ch2::InDscrCh2Spec>;
#[doc = "DMA_IN_DSCR_CH2_REG."]
pub mod in_dscr_ch2;
#[doc = "IN_DSCR_BF1_CH2 (r) register accessor: DMA_IN_DSCR_BF1_CH2_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`in_dscr_bf1_ch2::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@in_dscr_bf1_ch2`] module"]
#[doc(alias = "IN_DSCR_BF1_CH2")]
pub type InDscrBf1Ch2 = crate::Reg<in_dscr_bf1_ch2::InDscrBf1Ch2Spec>;
#[doc = "DMA_IN_DSCR_BF1_CH2_REG."]
pub mod in_dscr_bf1_ch2;
#[doc = "OUTFIFO_STATUS_CH2 (r) register accessor: DMA_OUTFIFO_STATUS_CH2_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`outfifo_status_ch2::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@outfifo_status_ch2`] module"]
#[doc(alias = "OUTFIFO_STATUS_CH2")]
pub type OutfifoStatusCh2 = crate::Reg<outfifo_status_ch2::OutfifoStatusCh2Spec>;
#[doc = "DMA_OUTFIFO_STATUS_CH2_REG."]
pub mod outfifo_status_ch2;
#[doc = "OUT_PUSH_CH2 (rw) register accessor: DMA_OUT_PUSH_CH2_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`out_push_ch2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`out_push_ch2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@out_push_ch2`] module"]
#[doc(alias = "OUT_PUSH_CH2")]
pub type OutPushCh2 = crate::Reg<out_push_ch2::OutPushCh2Spec>;
#[doc = "DMA_OUT_PUSH_CH2_REG."]
pub mod out_push_ch2;
#[doc = "OUT_STATE_CH2 (r) register accessor: DMA_OUT_STATE_CH2_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`out_state_ch2::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@out_state_ch2`] module"]
#[doc(alias = "OUT_STATE_CH2")]
pub type OutStateCh2 = crate::Reg<out_state_ch2::OutStateCh2Spec>;
#[doc = "DMA_OUT_STATE_CH2_REG."]
pub mod out_state_ch2;
#[doc = "OUT_EOF_BFR_DES_ADDR_CH2 (r) register accessor: DMA_OUT_EOF_BFR_DES_ADDR_CH2_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`out_eof_bfr_des_addr_ch2::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@out_eof_bfr_des_addr_ch2`] module"]
#[doc(alias = "OUT_EOF_BFR_DES_ADDR_CH2")]
pub type OutEofBfrDesAddrCh2 = crate::Reg<out_eof_bfr_des_addr_ch2::OutEofBfrDesAddrCh2Spec>;
#[doc = "DMA_OUT_EOF_BFR_DES_ADDR_CH2_REG."]
pub mod out_eof_bfr_des_addr_ch2;
#[doc = "OUT_DSCR_CH2 (r) register accessor: DMA_OUT_DSCR_CH2_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`out_dscr_ch2::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@out_dscr_ch2`] module"]
#[doc(alias = "OUT_DSCR_CH2")]
pub type OutDscrCh2 = crate::Reg<out_dscr_ch2::OutDscrCh2Spec>;
#[doc = "DMA_OUT_DSCR_CH2_REG."]
pub mod out_dscr_ch2;
#[doc = "OUT_DSCR_BF0_CH2 (r) register accessor: DMA_OUT_DSCR_BF0_CH2_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`out_dscr_bf0_ch2::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@out_dscr_bf0_ch2`] module"]
#[doc(alias = "OUT_DSCR_BF0_CH2")]
pub type OutDscrBf0Ch2 = crate::Reg<out_dscr_bf0_ch2::OutDscrBf0Ch2Spec>;
#[doc = "DMA_OUT_DSCR_BF0_CH2_REG."]
pub mod out_dscr_bf0_ch2;
#[doc = "OUT_DSCR_BF1_CH2 (r) register accessor: DMA_OUT_DSCR_BF1_CH2_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`out_dscr_bf1_ch2::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@out_dscr_bf1_ch2`] module"]
#[doc(alias = "OUT_DSCR_BF1_CH2")]
pub type OutDscrBf1Ch2 = crate::Reg<out_dscr_bf1_ch2::OutDscrBf1Ch2Spec>;
#[doc = "DMA_OUT_DSCR_BF1_CH2_REG."]
pub mod out_dscr_bf1_ch2;
