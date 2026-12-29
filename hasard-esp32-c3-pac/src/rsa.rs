#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    m_mem: [MMem; 96],
    _reserved1: [u8; 0x80],
    z_mem: [ZMem; 96],
    _reserved2: [u8; 0x80],
    y_mem: [YMem; 96],
    _reserved3: [u8; 0x80],
    x_mem: [XMem; 96],
    _reserved4: [u8; 0x80],
    m_prime: MPrime,
    mode: Mode,
    query_clean: QueryClean,
    set_start_modexp: SetStartModexp,
    set_start_modmult: SetStartModmult,
    set_start_mult: SetStartMult,
    query_idle: QueryIdle,
    int_clr: IntClr,
    constant_time: ConstantTime,
    search_enable: SearchEnable,
    search_pos: SearchPos,
    int_ena: IntEna,
    date: Date,
}
impl RegisterBlock {
    #[doc = "0x00..0x180 - The memory that stores M"]
    #[inline(always)]
    pub const fn m_mem(&self, n: usize) -> &MMem {
        &self.m_mem[n]
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x00..0x180 - The memory that stores M"]
    #[inline(always)]
    pub fn m_mem_iter(&self) -> impl Iterator<Item = &MMem> {
        self.m_mem.iter()
    }
    #[doc = "0x200..0x380 - The memory that stores Z"]
    #[inline(always)]
    pub const fn z_mem(&self, n: usize) -> &ZMem {
        &self.z_mem[n]
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x200..0x380 - The memory that stores Z"]
    #[inline(always)]
    pub fn z_mem_iter(&self) -> impl Iterator<Item = &ZMem> {
        self.z_mem.iter()
    }
    #[doc = "0x400..0x580 - The memory that stores Y"]
    #[inline(always)]
    pub const fn y_mem(&self, n: usize) -> &YMem {
        &self.y_mem[n]
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x400..0x580 - The memory that stores Y"]
    #[inline(always)]
    pub fn y_mem_iter(&self) -> impl Iterator<Item = &YMem> {
        self.y_mem.iter()
    }
    #[doc = "0x600..0x780 - The memory that stores X"]
    #[inline(always)]
    pub const fn x_mem(&self, n: usize) -> &XMem {
        &self.x_mem[n]
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x600..0x780 - The memory that stores X"]
    #[inline(always)]
    pub fn x_mem_iter(&self) -> impl Iterator<Item = &XMem> {
        self.x_mem.iter()
    }
    #[doc = "0x800 - RSA M_prime register"]
    #[inline(always)]
    pub const fn m_prime(&self) -> &MPrime {
        &self.m_prime
    }
    #[doc = "0x804 - RSA mode register"]
    #[inline(always)]
    pub const fn mode(&self) -> &Mode {
        &self.mode
    }
    #[doc = "0x808 - RSA query clean register"]
    #[inline(always)]
    pub const fn query_clean(&self) -> &QueryClean {
        &self.query_clean
    }
    #[doc = "0x80c - RSA modular exponentiation trigger register."]
    #[inline(always)]
    pub const fn set_start_modexp(&self) -> &SetStartModexp {
        &self.set_start_modexp
    }
    #[doc = "0x810 - RSA modular multiplication trigger register."]
    #[inline(always)]
    pub const fn set_start_modmult(&self) -> &SetStartModmult {
        &self.set_start_modmult
    }
    #[doc = "0x814 - RSA normal multiplication trigger register."]
    #[inline(always)]
    pub const fn set_start_mult(&self) -> &SetStartMult {
        &self.set_start_mult
    }
    #[doc = "0x818 - RSA query idle register"]
    #[inline(always)]
    pub const fn query_idle(&self) -> &QueryIdle {
        &self.query_idle
    }
    #[doc = "0x81c - RSA interrupt clear register"]
    #[inline(always)]
    pub const fn int_clr(&self) -> &IntClr {
        &self.int_clr
    }
    #[doc = "0x820 - RSA constant time option register"]
    #[inline(always)]
    pub const fn constant_time(&self) -> &ConstantTime {
        &self.constant_time
    }
    #[doc = "0x824 - RSA search option"]
    #[inline(always)]
    pub const fn search_enable(&self) -> &SearchEnable {
        &self.search_enable
    }
    #[doc = "0x828 - RSA search position configure register"]
    #[inline(always)]
    pub const fn search_pos(&self) -> &SearchPos {
        &self.search_pos
    }
    #[doc = "0x82c - RSA interrupt enable register"]
    #[inline(always)]
    pub const fn int_ena(&self) -> &IntEna {
        &self.int_ena
    }
    #[doc = "0x830 - RSA version control register"]
    #[inline(always)]
    pub const fn date(&self) -> &Date {
        &self.date
    }
}
#[doc = "M_MEM (rw) register accessor: The memory that stores M\n\nYou can [`read`](crate::Reg::read) this register and get [`m_mem::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`m_mem::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@m_mem`] module"]
#[doc(alias = "M_MEM")]
pub type MMem = crate::Reg<m_mem::MMemSpec>;
#[doc = "The memory that stores M"]
pub mod m_mem;
#[doc = "Z_MEM (rw) register accessor: The memory that stores Z\n\nYou can [`read`](crate::Reg::read) this register and get [`z_mem::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`z_mem::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@z_mem`] module"]
#[doc(alias = "Z_MEM")]
pub type ZMem = crate::Reg<z_mem::ZMemSpec>;
#[doc = "The memory that stores Z"]
pub mod z_mem;
#[doc = "Y_MEM (rw) register accessor: The memory that stores Y\n\nYou can [`read`](crate::Reg::read) this register and get [`y_mem::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`y_mem::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@y_mem`] module"]
#[doc(alias = "Y_MEM")]
pub type YMem = crate::Reg<y_mem::YMemSpec>;
#[doc = "The memory that stores Y"]
pub mod y_mem;
#[doc = "X_MEM (rw) register accessor: The memory that stores X\n\nYou can [`read`](crate::Reg::read) this register and get [`x_mem::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`x_mem::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@x_mem`] module"]
#[doc(alias = "X_MEM")]
pub type XMem = crate::Reg<x_mem::XMemSpec>;
#[doc = "The memory that stores X"]
pub mod x_mem;
#[doc = "M_PRIME (rw) register accessor: RSA M_prime register\n\nYou can [`read`](crate::Reg::read) this register and get [`m_prime::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`m_prime::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@m_prime`] module"]
#[doc(alias = "M_PRIME")]
pub type MPrime = crate::Reg<m_prime::MPrimeSpec>;
#[doc = "RSA M_prime register"]
pub mod m_prime;
#[doc = "MODE (rw) register accessor: RSA mode register\n\nYou can [`read`](crate::Reg::read) this register and get [`mode::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mode::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mode`] module"]
#[doc(alias = "MODE")]
pub type Mode = crate::Reg<mode::ModeSpec>;
#[doc = "RSA mode register"]
pub mod mode;
#[doc = "QUERY_CLEAN (r) register accessor: RSA query clean register\n\nYou can [`read`](crate::Reg::read) this register and get [`query_clean::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@query_clean`] module"]
#[doc(alias = "QUERY_CLEAN")]
pub type QueryClean = crate::Reg<query_clean::QueryCleanSpec>;
#[doc = "RSA query clean register"]
pub mod query_clean;
#[doc = "SET_START_MODEXP (w) register accessor: RSA modular exponentiation trigger register.\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`set_start_modexp::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@set_start_modexp`] module"]
#[doc(alias = "SET_START_MODEXP")]
pub type SetStartModexp = crate::Reg<set_start_modexp::SetStartModexpSpec>;
#[doc = "RSA modular exponentiation trigger register."]
pub mod set_start_modexp;
#[doc = "SET_START_MODMULT (w) register accessor: RSA modular multiplication trigger register.\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`set_start_modmult::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@set_start_modmult`] module"]
#[doc(alias = "SET_START_MODMULT")]
pub type SetStartModmult = crate::Reg<set_start_modmult::SetStartModmultSpec>;
#[doc = "RSA modular multiplication trigger register."]
pub mod set_start_modmult;
#[doc = "SET_START_MULT (w) register accessor: RSA normal multiplication trigger register.\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`set_start_mult::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@set_start_mult`] module"]
#[doc(alias = "SET_START_MULT")]
pub type SetStartMult = crate::Reg<set_start_mult::SetStartMultSpec>;
#[doc = "RSA normal multiplication trigger register."]
pub mod set_start_mult;
#[doc = "QUERY_IDLE (r) register accessor: RSA query idle register\n\nYou can [`read`](crate::Reg::read) this register and get [`query_idle::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@query_idle`] module"]
#[doc(alias = "QUERY_IDLE")]
pub type QueryIdle = crate::Reg<query_idle::QueryIdleSpec>;
#[doc = "RSA query idle register"]
pub mod query_idle;
#[doc = "INT_CLR (w) register accessor: RSA interrupt clear register\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`int_clr::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@int_clr`] module"]
#[doc(alias = "INT_CLR")]
pub type IntClr = crate::Reg<int_clr::IntClrSpec>;
#[doc = "RSA interrupt clear register"]
pub mod int_clr;
#[doc = "CONSTANT_TIME (rw) register accessor: RSA constant time option register\n\nYou can [`read`](crate::Reg::read) this register and get [`constant_time::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`constant_time::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@constant_time`] module"]
#[doc(alias = "CONSTANT_TIME")]
pub type ConstantTime = crate::Reg<constant_time::ConstantTimeSpec>;
#[doc = "RSA constant time option register"]
pub mod constant_time;
#[doc = "SEARCH_ENABLE (rw) register accessor: RSA search option\n\nYou can [`read`](crate::Reg::read) this register and get [`search_enable::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`search_enable::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@search_enable`] module"]
#[doc(alias = "SEARCH_ENABLE")]
pub type SearchEnable = crate::Reg<search_enable::SearchEnableSpec>;
#[doc = "RSA search option"]
pub mod search_enable;
#[doc = "SEARCH_POS (rw) register accessor: RSA search position configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`search_pos::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`search_pos::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@search_pos`] module"]
#[doc(alias = "SEARCH_POS")]
pub type SearchPos = crate::Reg<search_pos::SearchPosSpec>;
#[doc = "RSA search position configure register"]
pub mod search_pos;
#[doc = "INT_ENA (rw) register accessor: RSA interrupt enable register\n\nYou can [`read`](crate::Reg::read) this register and get [`int_ena::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`int_ena::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@int_ena`] module"]
#[doc(alias = "INT_ENA")]
pub type IntEna = crate::Reg<int_ena::IntEnaSpec>;
#[doc = "RSA interrupt enable register"]
pub mod int_ena;
#[doc = "DATE (rw) register accessor: RSA version control register\n\nYou can [`read`](crate::Reg::read) this register and get [`date::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`date::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@date`] module"]
#[doc(alias = "DATE")]
pub type Date = crate::Reg<date::DateSpec>;
#[doc = "RSA version control register"]
pub mod date;
