#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    ep1: Ep1,
    ep1_conf: Ep1Conf,
    int_raw: IntRaw,
    int_st: IntSt,
    int_ena: IntEna,
    int_clr: IntClr,
    conf0: Conf0,
    test: Test,
    jfifo_st: JfifoSt,
    fram_num: FramNum,
    in_ep0_st: InEp0St,
    in_ep1_st: InEp1St,
    in_ep2_st: InEp2St,
    in_ep3_st: InEp3St,
    out_ep0_st: OutEp0St,
    out_ep1_st: OutEp1St,
    out_ep2_st: OutEp2St,
    misc_conf: MiscConf,
    mem_conf: MemConf,
    _reserved19: [u8; 0x34],
    date: Date,
}
impl RegisterBlock {
    #[doc = "0x00 - USB_DEVICE_EP1_REG."]
    #[inline(always)]
    pub const fn ep1(&self) -> &Ep1 {
        &self.ep1
    }
    #[doc = "0x04 - USB_DEVICE_EP1_CONF_REG."]
    #[inline(always)]
    pub const fn ep1_conf(&self) -> &Ep1Conf {
        &self.ep1_conf
    }
    #[doc = "0x08 - USB_DEVICE_INT_RAW_REG."]
    #[inline(always)]
    pub const fn int_raw(&self) -> &IntRaw {
        &self.int_raw
    }
    #[doc = "0x0c - USB_DEVICE_INT_ST_REG."]
    #[inline(always)]
    pub const fn int_st(&self) -> &IntSt {
        &self.int_st
    }
    #[doc = "0x10 - USB_DEVICE_INT_ENA_REG."]
    #[inline(always)]
    pub const fn int_ena(&self) -> &IntEna {
        &self.int_ena
    }
    #[doc = "0x14 - USB_DEVICE_INT_CLR_REG."]
    #[inline(always)]
    pub const fn int_clr(&self) -> &IntClr {
        &self.int_clr
    }
    #[doc = "0x18 - USB_DEVICE_CONF0_REG."]
    #[inline(always)]
    pub const fn conf0(&self) -> &Conf0 {
        &self.conf0
    }
    #[doc = "0x1c - USB_DEVICE_TEST_REG."]
    #[inline(always)]
    pub const fn test(&self) -> &Test {
        &self.test
    }
    #[doc = "0x20 - USB_DEVICE_JFIFO_ST_REG."]
    #[inline(always)]
    pub const fn jfifo_st(&self) -> &JfifoSt {
        &self.jfifo_st
    }
    #[doc = "0x24 - USB_DEVICE_FRAM_NUM_REG."]
    #[inline(always)]
    pub const fn fram_num(&self) -> &FramNum {
        &self.fram_num
    }
    #[doc = "0x28 - USB_DEVICE_IN_EP0_ST_REG."]
    #[inline(always)]
    pub const fn in_ep0_st(&self) -> &InEp0St {
        &self.in_ep0_st
    }
    #[doc = "0x2c - USB_DEVICE_IN_EP1_ST_REG."]
    #[inline(always)]
    pub const fn in_ep1_st(&self) -> &InEp1St {
        &self.in_ep1_st
    }
    #[doc = "0x30 - USB_DEVICE_IN_EP2_ST_REG."]
    #[inline(always)]
    pub const fn in_ep2_st(&self) -> &InEp2St {
        &self.in_ep2_st
    }
    #[doc = "0x34 - USB_DEVICE_IN_EP3_ST_REG."]
    #[inline(always)]
    pub const fn in_ep3_st(&self) -> &InEp3St {
        &self.in_ep3_st
    }
    #[doc = "0x38 - USB_DEVICE_OUT_EP0_ST_REG."]
    #[inline(always)]
    pub const fn out_ep0_st(&self) -> &OutEp0St {
        &self.out_ep0_st
    }
    #[doc = "0x3c - USB_DEVICE_OUT_EP1_ST_REG."]
    #[inline(always)]
    pub const fn out_ep1_st(&self) -> &OutEp1St {
        &self.out_ep1_st
    }
    #[doc = "0x40 - USB_DEVICE_OUT_EP2_ST_REG."]
    #[inline(always)]
    pub const fn out_ep2_st(&self) -> &OutEp2St {
        &self.out_ep2_st
    }
    #[doc = "0x44 - USB_DEVICE_MISC_CONF_REG."]
    #[inline(always)]
    pub const fn misc_conf(&self) -> &MiscConf {
        &self.misc_conf
    }
    #[doc = "0x48 - USB_DEVICE_MEM_CONF_REG."]
    #[inline(always)]
    pub const fn mem_conf(&self) -> &MemConf {
        &self.mem_conf
    }
    #[doc = "0x80 - USB_DEVICE_DATE_REG."]
    #[inline(always)]
    pub const fn date(&self) -> &Date {
        &self.date
    }
}
#[doc = "EP1 (rw) register accessor: USB_DEVICE_EP1_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`ep1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ep1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ep1`] module"]
#[doc(alias = "EP1")]
pub type Ep1 = crate::Reg<ep1::Ep1Spec>;
#[doc = "USB_DEVICE_EP1_REG."]
pub mod ep1;
#[doc = "EP1_CONF (rw) register accessor: USB_DEVICE_EP1_CONF_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`ep1_conf::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ep1_conf::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ep1_conf`] module"]
#[doc(alias = "EP1_CONF")]
pub type Ep1Conf = crate::Reg<ep1_conf::Ep1ConfSpec>;
#[doc = "USB_DEVICE_EP1_CONF_REG."]
pub mod ep1_conf;
#[doc = "INT_RAW (rw) register accessor: USB_DEVICE_INT_RAW_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`int_raw::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`int_raw::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@int_raw`] module"]
#[doc(alias = "INT_RAW")]
pub type IntRaw = crate::Reg<int_raw::IntRawSpec>;
#[doc = "USB_DEVICE_INT_RAW_REG."]
pub mod int_raw;
#[doc = "INT_ST (r) register accessor: USB_DEVICE_INT_ST_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`int_st::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@int_st`] module"]
#[doc(alias = "INT_ST")]
pub type IntSt = crate::Reg<int_st::IntStSpec>;
#[doc = "USB_DEVICE_INT_ST_REG."]
pub mod int_st;
#[doc = "INT_ENA (rw) register accessor: USB_DEVICE_INT_ENA_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`int_ena::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`int_ena::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@int_ena`] module"]
#[doc(alias = "INT_ENA")]
pub type IntEna = crate::Reg<int_ena::IntEnaSpec>;
#[doc = "USB_DEVICE_INT_ENA_REG."]
pub mod int_ena;
#[doc = "INT_CLR (w) register accessor: USB_DEVICE_INT_CLR_REG.\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`int_clr::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@int_clr`] module"]
#[doc(alias = "INT_CLR")]
pub type IntClr = crate::Reg<int_clr::IntClrSpec>;
#[doc = "USB_DEVICE_INT_CLR_REG."]
pub mod int_clr;
#[doc = "CONF0 (rw) register accessor: USB_DEVICE_CONF0_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`conf0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`conf0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@conf0`] module"]
#[doc(alias = "CONF0")]
pub type Conf0 = crate::Reg<conf0::Conf0Spec>;
#[doc = "USB_DEVICE_CONF0_REG."]
pub mod conf0;
#[doc = "TEST (rw) register accessor: USB_DEVICE_TEST_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`test::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`test::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@test`] module"]
#[doc(alias = "TEST")]
pub type Test = crate::Reg<test::TestSpec>;
#[doc = "USB_DEVICE_TEST_REG."]
pub mod test;
#[doc = "JFIFO_ST (rw) register accessor: USB_DEVICE_JFIFO_ST_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`jfifo_st::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`jfifo_st::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@jfifo_st`] module"]
#[doc(alias = "JFIFO_ST")]
pub type JfifoSt = crate::Reg<jfifo_st::JfifoStSpec>;
#[doc = "USB_DEVICE_JFIFO_ST_REG."]
pub mod jfifo_st;
#[doc = "FRAM_NUM (r) register accessor: USB_DEVICE_FRAM_NUM_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`fram_num::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@fram_num`] module"]
#[doc(alias = "FRAM_NUM")]
pub type FramNum = crate::Reg<fram_num::FramNumSpec>;
#[doc = "USB_DEVICE_FRAM_NUM_REG."]
pub mod fram_num;
#[doc = "IN_EP0_ST (r) register accessor: USB_DEVICE_IN_EP0_ST_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`in_ep0_st::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@in_ep0_st`] module"]
#[doc(alias = "IN_EP0_ST")]
pub type InEp0St = crate::Reg<in_ep0_st::InEp0StSpec>;
#[doc = "USB_DEVICE_IN_EP0_ST_REG."]
pub mod in_ep0_st;
#[doc = "IN_EP1_ST (r) register accessor: USB_DEVICE_IN_EP1_ST_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`in_ep1_st::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@in_ep1_st`] module"]
#[doc(alias = "IN_EP1_ST")]
pub type InEp1St = crate::Reg<in_ep1_st::InEp1StSpec>;
#[doc = "USB_DEVICE_IN_EP1_ST_REG."]
pub mod in_ep1_st;
#[doc = "IN_EP2_ST (r) register accessor: USB_DEVICE_IN_EP2_ST_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`in_ep2_st::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@in_ep2_st`] module"]
#[doc(alias = "IN_EP2_ST")]
pub type InEp2St = crate::Reg<in_ep2_st::InEp2StSpec>;
#[doc = "USB_DEVICE_IN_EP2_ST_REG."]
pub mod in_ep2_st;
#[doc = "IN_EP3_ST (r) register accessor: USB_DEVICE_IN_EP3_ST_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`in_ep3_st::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@in_ep3_st`] module"]
#[doc(alias = "IN_EP3_ST")]
pub type InEp3St = crate::Reg<in_ep3_st::InEp3StSpec>;
#[doc = "USB_DEVICE_IN_EP3_ST_REG."]
pub mod in_ep3_st;
#[doc = "OUT_EP0_ST (r) register accessor: USB_DEVICE_OUT_EP0_ST_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`out_ep0_st::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@out_ep0_st`] module"]
#[doc(alias = "OUT_EP0_ST")]
pub type OutEp0St = crate::Reg<out_ep0_st::OutEp0StSpec>;
#[doc = "USB_DEVICE_OUT_EP0_ST_REG."]
pub mod out_ep0_st;
#[doc = "OUT_EP1_ST (r) register accessor: USB_DEVICE_OUT_EP1_ST_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`out_ep1_st::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@out_ep1_st`] module"]
#[doc(alias = "OUT_EP1_ST")]
pub type OutEp1St = crate::Reg<out_ep1_st::OutEp1StSpec>;
#[doc = "USB_DEVICE_OUT_EP1_ST_REG."]
pub mod out_ep1_st;
#[doc = "OUT_EP2_ST (r) register accessor: USB_DEVICE_OUT_EP2_ST_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`out_ep2_st::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@out_ep2_st`] module"]
#[doc(alias = "OUT_EP2_ST")]
pub type OutEp2St = crate::Reg<out_ep2_st::OutEp2StSpec>;
#[doc = "USB_DEVICE_OUT_EP2_ST_REG."]
pub mod out_ep2_st;
#[doc = "MISC_CONF (rw) register accessor: USB_DEVICE_MISC_CONF_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`misc_conf::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`misc_conf::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@misc_conf`] module"]
#[doc(alias = "MISC_CONF")]
pub type MiscConf = crate::Reg<misc_conf::MiscConfSpec>;
#[doc = "USB_DEVICE_MISC_CONF_REG."]
pub mod misc_conf;
#[doc = "MEM_CONF (rw) register accessor: USB_DEVICE_MEM_CONF_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`mem_conf::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mem_conf::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mem_conf`] module"]
#[doc(alias = "MEM_CONF")]
pub type MemConf = crate::Reg<mem_conf::MemConfSpec>;
#[doc = "USB_DEVICE_MEM_CONF_REG."]
pub mod mem_conf;
#[doc = "DATE (rw) register accessor: USB_DEVICE_DATE_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`date::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`date::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@date`] module"]
#[doc(alias = "DATE")]
pub type Date = crate::Reg<date::DateSpec>;
#[doc = "USB_DEVICE_DATE_REG."]
pub mod date;
