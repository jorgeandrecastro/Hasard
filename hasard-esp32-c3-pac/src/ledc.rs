#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    ch_conf0: (),
    _reserved1: [u8; 0x04],
    ch_hpoint: (),
    _reserved2: [u8; 0x04],
    ch_duty: (),
    _reserved3: [u8; 0x04],
    ch_conf1: (),
    _reserved4: [u8; 0x04],
    ch_duty_r: (),
    _reserved5: [u8; 0x90],
    timer_conf: (),
    _reserved6: [u8; 0x04],
    timer_value: (),
    _reserved7: [u8; 0x1c],
    int_raw: IntRaw,
    int_st: IntSt,
    int_ena: IntEna,
    int_clr: IntClr,
    conf: Conf,
    _reserved12: [u8; 0x28],
    date: Date,
}
impl RegisterBlock {
    #[doc = "0x00..0x18 - LEDC_LSCH%s_CONF%s."]
    #[inline(always)]
    pub const fn ch_conf0(&self, n: usize) -> &ChConf0 {
        #[allow(clippy::no_effect)]
        [(); 6][n];
        unsafe { &*core::ptr::from_ref(self).cast::<u8>().add(20 * n).cast() }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x00..0x18 - LEDC_LSCH%s_CONF%s."]
    #[inline(always)]
    pub fn ch_conf0_iter(&self) -> impl Iterator<Item = &ChConf0> {
        (0..6).map(move |n| unsafe { &*core::ptr::from_ref(self).cast::<u8>().add(20 * n).cast() })
    }
    #[doc = "0x00 - LEDC_LSCH0_CONF0."]
    #[inline(always)]
    pub const fn ch0_conf0(&self) -> &ChConf0 {
        self.ch_conf0(0)
    }
    #[doc = "0x14 - LEDC_LSCH1_CONF1."]
    #[inline(always)]
    pub const fn ch1_conf0(&self) -> &ChConf0 {
        self.ch_conf0(1)
    }
    #[doc = "0x28 - LEDC_LSCH2_CONF2."]
    #[inline(always)]
    pub const fn ch2_conf0(&self) -> &ChConf0 {
        self.ch_conf0(2)
    }
    #[doc = "0x3c - LEDC_LSCH3_CONF3."]
    #[inline(always)]
    pub const fn ch3_conf0(&self) -> &ChConf0 {
        self.ch_conf0(3)
    }
    #[doc = "0x50 - LEDC_LSCH4_CONF4."]
    #[inline(always)]
    pub const fn ch4_conf0(&self) -> &ChConf0 {
        self.ch_conf0(4)
    }
    #[doc = "0x64 - LEDC_LSCH5_CONF5."]
    #[inline(always)]
    pub const fn ch5_conf0(&self) -> &ChConf0 {
        self.ch_conf0(5)
    }
    #[doc = "0x04..0x1c - LEDC_LSCH%s_HPOINT."]
    #[inline(always)]
    pub const fn ch_hpoint(&self, n: usize) -> &ChHpoint {
        #[allow(clippy::no_effect)]
        [(); 6][n];
        unsafe { &*core::ptr::from_ref(self).cast::<u8>().add(4).add(20 * n).cast() }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x04..0x1c - LEDC_LSCH%s_HPOINT."]
    #[inline(always)]
    pub fn ch_hpoint_iter(&self) -> impl Iterator<Item = &ChHpoint> {
        (0..6).map(move |n| unsafe { &*core::ptr::from_ref(self).cast::<u8>().add(4).add(20 * n).cast() })
    }
    #[doc = "0x04 - LEDC_LSCH0_HPOINT."]
    #[inline(always)]
    pub const fn ch0_hpoint(&self) -> &ChHpoint {
        self.ch_hpoint(0)
    }
    #[doc = "0x18 - LEDC_LSCH1_HPOINT."]
    #[inline(always)]
    pub const fn ch1_hpoint(&self) -> &ChHpoint {
        self.ch_hpoint(1)
    }
    #[doc = "0x2c - LEDC_LSCH2_HPOINT."]
    #[inline(always)]
    pub const fn ch2_hpoint(&self) -> &ChHpoint {
        self.ch_hpoint(2)
    }
    #[doc = "0x40 - LEDC_LSCH3_HPOINT."]
    #[inline(always)]
    pub const fn ch3_hpoint(&self) -> &ChHpoint {
        self.ch_hpoint(3)
    }
    #[doc = "0x54 - LEDC_LSCH4_HPOINT."]
    #[inline(always)]
    pub const fn ch4_hpoint(&self) -> &ChHpoint {
        self.ch_hpoint(4)
    }
    #[doc = "0x68 - LEDC_LSCH5_HPOINT."]
    #[inline(always)]
    pub const fn ch5_hpoint(&self) -> &ChHpoint {
        self.ch_hpoint(5)
    }
    #[doc = "0x08..0x20 - LEDC_LSCH%s_DUTY."]
    #[inline(always)]
    pub const fn ch_duty(&self, n: usize) -> &ChDuty {
        #[allow(clippy::no_effect)]
        [(); 6][n];
        unsafe { &*core::ptr::from_ref(self).cast::<u8>().add(8).add(20 * n).cast() }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x08..0x20 - LEDC_LSCH%s_DUTY."]
    #[inline(always)]
    pub fn ch_duty_iter(&self) -> impl Iterator<Item = &ChDuty> {
        (0..6).map(move |n| unsafe { &*core::ptr::from_ref(self).cast::<u8>().add(8).add(20 * n).cast() })
    }
    #[doc = "0x08 - LEDC_LSCH0_DUTY."]
    #[inline(always)]
    pub const fn ch0_duty(&self) -> &ChDuty {
        self.ch_duty(0)
    }
    #[doc = "0x1c - LEDC_LSCH1_DUTY."]
    #[inline(always)]
    pub const fn ch1_duty(&self) -> &ChDuty {
        self.ch_duty(1)
    }
    #[doc = "0x30 - LEDC_LSCH2_DUTY."]
    #[inline(always)]
    pub const fn ch2_duty(&self) -> &ChDuty {
        self.ch_duty(2)
    }
    #[doc = "0x44 - LEDC_LSCH3_DUTY."]
    #[inline(always)]
    pub const fn ch3_duty(&self) -> &ChDuty {
        self.ch_duty(3)
    }
    #[doc = "0x58 - LEDC_LSCH4_DUTY."]
    #[inline(always)]
    pub const fn ch4_duty(&self) -> &ChDuty {
        self.ch_duty(4)
    }
    #[doc = "0x6c - LEDC_LSCH5_DUTY."]
    #[inline(always)]
    pub const fn ch5_duty(&self) -> &ChDuty {
        self.ch_duty(5)
    }
    #[doc = "0x0c..0x24 - LEDC_LSCH%s_CONF1."]
    #[inline(always)]
    pub const fn ch_conf1(&self, n: usize) -> &ChConf1 {
        #[allow(clippy::no_effect)]
        [(); 6][n];
        unsafe { &*core::ptr::from_ref(self).cast::<u8>().add(12).add(20 * n).cast() }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x0c..0x24 - LEDC_LSCH%s_CONF1."]
    #[inline(always)]
    pub fn ch_conf1_iter(&self) -> impl Iterator<Item = &ChConf1> {
        (0..6).map(move |n| unsafe { &*core::ptr::from_ref(self).cast::<u8>().add(12).add(20 * n).cast() })
    }
    #[doc = "0x0c - LEDC_LSCH0_CONF1."]
    #[inline(always)]
    pub const fn ch0_conf1(&self) -> &ChConf1 {
        self.ch_conf1(0)
    }
    #[doc = "0x20 - LEDC_LSCH1_CONF1."]
    #[inline(always)]
    pub const fn ch1_conf1(&self) -> &ChConf1 {
        self.ch_conf1(1)
    }
    #[doc = "0x34 - LEDC_LSCH2_CONF1."]
    #[inline(always)]
    pub const fn ch2_conf1(&self) -> &ChConf1 {
        self.ch_conf1(2)
    }
    #[doc = "0x48 - LEDC_LSCH3_CONF1."]
    #[inline(always)]
    pub const fn ch3_conf1(&self) -> &ChConf1 {
        self.ch_conf1(3)
    }
    #[doc = "0x5c - LEDC_LSCH4_CONF1."]
    #[inline(always)]
    pub const fn ch4_conf1(&self) -> &ChConf1 {
        self.ch_conf1(4)
    }
    #[doc = "0x70 - LEDC_LSCH5_CONF1."]
    #[inline(always)]
    pub const fn ch5_conf1(&self) -> &ChConf1 {
        self.ch_conf1(5)
    }
    #[doc = "0x10..0x28 - LEDC_LSCH%s_DUTY_R."]
    #[inline(always)]
    pub const fn ch_duty_r(&self, n: usize) -> &ChDutyR {
        #[allow(clippy::no_effect)]
        [(); 6][n];
        unsafe { &*core::ptr::from_ref(self).cast::<u8>().add(16).add(20 * n).cast() }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x10..0x28 - LEDC_LSCH%s_DUTY_R."]
    #[inline(always)]
    pub fn ch_duty_r_iter(&self) -> impl Iterator<Item = &ChDutyR> {
        (0..6).map(move |n| unsafe { &*core::ptr::from_ref(self).cast::<u8>().add(16).add(20 * n).cast() })
    }
    #[doc = "0x10 - LEDC_LSCH0_DUTY_R."]
    #[inline(always)]
    pub const fn ch0_duty_r(&self) -> &ChDutyR {
        self.ch_duty_r(0)
    }
    #[doc = "0x24 - LEDC_LSCH1_DUTY_R."]
    #[inline(always)]
    pub const fn ch1_duty_r(&self) -> &ChDutyR {
        self.ch_duty_r(1)
    }
    #[doc = "0x38 - LEDC_LSCH2_DUTY_R."]
    #[inline(always)]
    pub const fn ch2_duty_r(&self) -> &ChDutyR {
        self.ch_duty_r(2)
    }
    #[doc = "0x4c - LEDC_LSCH3_DUTY_R."]
    #[inline(always)]
    pub const fn ch3_duty_r(&self) -> &ChDutyR {
        self.ch_duty_r(3)
    }
    #[doc = "0x60 - LEDC_LSCH4_DUTY_R."]
    #[inline(always)]
    pub const fn ch4_duty_r(&self) -> &ChDutyR {
        self.ch_duty_r(4)
    }
    #[doc = "0x74 - LEDC_LSCH5_DUTY_R."]
    #[inline(always)]
    pub const fn ch5_duty_r(&self) -> &ChDutyR {
        self.ch_duty_r(5)
    }
    #[doc = "0xa0..0xb0 - LEDC_LSTIMER%s_CONF."]
    #[inline(always)]
    pub const fn timer_conf(&self, n: usize) -> &TimerConf {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { &*core::ptr::from_ref(self).cast::<u8>().add(160).add(8 * n).cast() }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0xa0..0xb0 - LEDC_LSTIMER%s_CONF."]
    #[inline(always)]
    pub fn timer_conf_iter(&self) -> impl Iterator<Item = &TimerConf> {
        (0..4).map(move |n| unsafe { &*core::ptr::from_ref(self).cast::<u8>().add(160).add(8 * n).cast() })
    }
    #[doc = "0xa0 - LEDC_LSTIMER0_CONF."]
    #[inline(always)]
    pub const fn timer0_conf(&self) -> &TimerConf {
        self.timer_conf(0)
    }
    #[doc = "0xa8 - LEDC_LSTIMER1_CONF."]
    #[inline(always)]
    pub const fn timer1_conf(&self) -> &TimerConf {
        self.timer_conf(1)
    }
    #[doc = "0xb0 - LEDC_LSTIMER2_CONF."]
    #[inline(always)]
    pub const fn timer2_conf(&self) -> &TimerConf {
        self.timer_conf(2)
    }
    #[doc = "0xb8 - LEDC_LSTIMER3_CONF."]
    #[inline(always)]
    pub const fn timer3_conf(&self) -> &TimerConf {
        self.timer_conf(3)
    }
    #[doc = "0xa4..0xb4 - LEDC_LSTIMER%s_VALUE."]
    #[inline(always)]
    pub const fn timer_value(&self, n: usize) -> &TimerValue {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { &*core::ptr::from_ref(self).cast::<u8>().add(164).add(8 * n).cast() }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0xa4..0xb4 - LEDC_LSTIMER%s_VALUE."]
    #[inline(always)]
    pub fn timer_value_iter(&self) -> impl Iterator<Item = &TimerValue> {
        (0..4).map(move |n| unsafe { &*core::ptr::from_ref(self).cast::<u8>().add(164).add(8 * n).cast() })
    }
    #[doc = "0xa4 - LEDC_LSTIMER0_VALUE."]
    #[inline(always)]
    pub const fn timer0_value(&self) -> &TimerValue {
        self.timer_value(0)
    }
    #[doc = "0xac - LEDC_LSTIMER1_VALUE."]
    #[inline(always)]
    pub const fn timer1_value(&self) -> &TimerValue {
        self.timer_value(1)
    }
    #[doc = "0xb4 - LEDC_LSTIMER2_VALUE."]
    #[inline(always)]
    pub const fn timer2_value(&self) -> &TimerValue {
        self.timer_value(2)
    }
    #[doc = "0xbc - LEDC_LSTIMER3_VALUE."]
    #[inline(always)]
    pub const fn timer3_value(&self) -> &TimerValue {
        self.timer_value(3)
    }
    #[doc = "0xc0 - LEDC_INT_RAW."]
    #[inline(always)]
    pub const fn int_raw(&self) -> &IntRaw {
        &self.int_raw
    }
    #[doc = "0xc4 - LEDC_INT_ST."]
    #[inline(always)]
    pub const fn int_st(&self) -> &IntSt {
        &self.int_st
    }
    #[doc = "0xc8 - LEDC_INT_ENA."]
    #[inline(always)]
    pub const fn int_ena(&self) -> &IntEna {
        &self.int_ena
    }
    #[doc = "0xcc - LEDC_INT_CLR."]
    #[inline(always)]
    pub const fn int_clr(&self) -> &IntClr {
        &self.int_clr
    }
    #[doc = "0xd0 - LEDC_CONF."]
    #[inline(always)]
    pub const fn conf(&self) -> &Conf {
        &self.conf
    }
    #[doc = "0xfc - LEDC_DATE."]
    #[inline(always)]
    pub const fn date(&self) -> &Date {
        &self.date
    }
}
#[doc = "CH_CONF0 (rw) register accessor: LEDC_LSCH%s_CONF%s.\n\nYou can [`read`](crate::Reg::read) this register and get [`ch_conf0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ch_conf0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ch_conf0`] module"]
#[doc(alias = "CH_CONF0")]
pub type ChConf0 = crate::Reg<ch_conf0::ChConf0Spec>;
#[doc = "LEDC_LSCH%s_CONF%s."]
pub mod ch_conf0;
#[doc = "CH_HPOINT (rw) register accessor: LEDC_LSCH%s_HPOINT.\n\nYou can [`read`](crate::Reg::read) this register and get [`ch_hpoint::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ch_hpoint::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ch_hpoint`] module"]
#[doc(alias = "CH_HPOINT")]
pub type ChHpoint = crate::Reg<ch_hpoint::ChHpointSpec>;
#[doc = "LEDC_LSCH%s_HPOINT."]
pub mod ch_hpoint;
#[doc = "CH_DUTY (rw) register accessor: LEDC_LSCH%s_DUTY.\n\nYou can [`read`](crate::Reg::read) this register and get [`ch_duty::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ch_duty::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ch_duty`] module"]
#[doc(alias = "CH_DUTY")]
pub type ChDuty = crate::Reg<ch_duty::ChDutySpec>;
#[doc = "LEDC_LSCH%s_DUTY."]
pub mod ch_duty;
#[doc = "CH_CONF1 (rw) register accessor: LEDC_LSCH%s_CONF1.\n\nYou can [`read`](crate::Reg::read) this register and get [`ch_conf1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ch_conf1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ch_conf1`] module"]
#[doc(alias = "CH_CONF1")]
pub type ChConf1 = crate::Reg<ch_conf1::ChConf1Spec>;
#[doc = "LEDC_LSCH%s_CONF1."]
pub mod ch_conf1;
#[doc = "CH_DUTY_R (r) register accessor: LEDC_LSCH%s_DUTY_R.\n\nYou can [`read`](crate::Reg::read) this register and get [`ch_duty_r::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ch_duty_r`] module"]
#[doc(alias = "CH_DUTY_R")]
pub type ChDutyR = crate::Reg<ch_duty_r::ChDutyRSpec>;
#[doc = "LEDC_LSCH%s_DUTY_R."]
pub mod ch_duty_r;
#[doc = "TIMER_CONF (rw) register accessor: LEDC_LSTIMER%s_CONF.\n\nYou can [`read`](crate::Reg::read) this register and get [`timer_conf::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer_conf::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timer_conf`] module"]
#[doc(alias = "TIMER_CONF")]
pub type TimerConf = crate::Reg<timer_conf::TimerConfSpec>;
#[doc = "LEDC_LSTIMER%s_CONF."]
pub mod timer_conf;
#[doc = "TIMER_VALUE (r) register accessor: LEDC_LSTIMER%s_VALUE.\n\nYou can [`read`](crate::Reg::read) this register and get [`timer_value::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timer_value`] module"]
#[doc(alias = "TIMER_VALUE")]
pub type TimerValue = crate::Reg<timer_value::TimerValueSpec>;
#[doc = "LEDC_LSTIMER%s_VALUE."]
pub mod timer_value;
#[doc = "INT_RAW (rw) register accessor: LEDC_INT_RAW.\n\nYou can [`read`](crate::Reg::read) this register and get [`int_raw::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`int_raw::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@int_raw`] module"]
#[doc(alias = "INT_RAW")]
pub type IntRaw = crate::Reg<int_raw::IntRawSpec>;
#[doc = "LEDC_INT_RAW."]
pub mod int_raw;
#[doc = "INT_ST (r) register accessor: LEDC_INT_ST.\n\nYou can [`read`](crate::Reg::read) this register and get [`int_st::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@int_st`] module"]
#[doc(alias = "INT_ST")]
pub type IntSt = crate::Reg<int_st::IntStSpec>;
#[doc = "LEDC_INT_ST."]
pub mod int_st;
#[doc = "INT_ENA (rw) register accessor: LEDC_INT_ENA.\n\nYou can [`read`](crate::Reg::read) this register and get [`int_ena::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`int_ena::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@int_ena`] module"]
#[doc(alias = "INT_ENA")]
pub type IntEna = crate::Reg<int_ena::IntEnaSpec>;
#[doc = "LEDC_INT_ENA."]
pub mod int_ena;
#[doc = "INT_CLR (w) register accessor: LEDC_INT_CLR.\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`int_clr::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@int_clr`] module"]
#[doc(alias = "INT_CLR")]
pub type IntClr = crate::Reg<int_clr::IntClrSpec>;
#[doc = "LEDC_INT_CLR."]
pub mod int_clr;
#[doc = "CONF (rw) register accessor: LEDC_CONF.\n\nYou can [`read`](crate::Reg::read) this register and get [`conf::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`conf::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@conf`] module"]
#[doc(alias = "CONF")]
pub type Conf = crate::Reg<conf::ConfSpec>;
#[doc = "LEDC_CONF."]
pub mod conf;
#[doc = "DATE (rw) register accessor: LEDC_DATE.\n\nYou can [`read`](crate::Reg::read) this register and get [`date::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`date::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@date`] module"]
#[doc(alias = "DATE")]
pub type Date = crate::Reg<date::DateSpec>;
#[doc = "LEDC_DATE."]
pub mod date;
