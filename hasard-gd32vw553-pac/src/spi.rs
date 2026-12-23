#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    ctl0: Ctl0,
    ctl1: Ctl1,
    stat: Stat,
    data: Data,
    crcpoly: Crcpoly,
    rcrc: Rcrc,
    tcrc: Tcrc,
}
impl RegisterBlock {
    #[doc = "0x00 - < SPI control register 0"]
    #[inline(always)]
    pub const fn ctl0(&self) -> &Ctl0 {
        &self.ctl0
    }
    #[doc = "0x04 - < SPI control register 1"]
    #[inline(always)]
    pub const fn ctl1(&self) -> &Ctl1 {
        &self.ctl1
    }
    #[doc = "0x08 - < SPI status register"]
    #[inline(always)]
    pub const fn stat(&self) -> &Stat {
        &self.stat
    }
    #[doc = "0x0c - < SPI data register"]
    #[inline(always)]
    pub const fn data(&self) -> &Data {
        &self.data
    }
    #[doc = "0x10 - < SPI CRC polynomial register"]
    #[inline(always)]
    pub const fn crcpoly(&self) -> &Crcpoly {
        &self.crcpoly
    }
    #[doc = "0x14 - < SPI receive CRC register"]
    #[inline(always)]
    pub const fn rcrc(&self) -> &Rcrc {
        &self.rcrc
    }
    #[doc = "0x18 - < SPI transmit CRC register"]
    #[inline(always)]
    pub const fn tcrc(&self) -> &Tcrc {
        &self.tcrc
    }
}
#[doc = "ctl0 (rw) register accessor: < SPI control register 0\n\nYou can [`read`](crate::Reg::read) this register and get [`ctl0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctl0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctl0`] module"]
#[doc(alias = "ctl0")]
pub type Ctl0 = crate::Reg<ctl0::Ctl0Spec>;
#[doc = "< SPI control register 0"]
pub mod ctl0;
#[doc = "ctl1 (rw) register accessor: < SPI control register 1\n\nYou can [`read`](crate::Reg::read) this register and get [`ctl1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctl1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctl1`] module"]
#[doc(alias = "ctl1")]
pub type Ctl1 = crate::Reg<ctl1::Ctl1Spec>;
#[doc = "< SPI control register 1"]
pub mod ctl1;
#[doc = "stat (rw) register accessor: < SPI status register\n\nYou can [`read`](crate::Reg::read) this register and get [`stat::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`stat::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@stat`] module"]
#[doc(alias = "stat")]
pub type Stat = crate::Reg<stat::StatSpec>;
#[doc = "< SPI status register"]
pub mod stat;
#[doc = "data (rw) register accessor: < SPI data register\n\nYou can [`read`](crate::Reg::read) this register and get [`data::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`data::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@data`] module"]
#[doc(alias = "data")]
pub type Data = crate::Reg<data::DataSpec>;
#[doc = "< SPI data register"]
pub mod data;
#[doc = "crcpoly (rw) register accessor: < SPI CRC polynomial register\n\nYou can [`read`](crate::Reg::read) this register and get [`crcpoly::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`crcpoly::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@crcpoly`] module"]
#[doc(alias = "crcpoly")]
pub type Crcpoly = crate::Reg<crcpoly::CrcpolySpec>;
#[doc = "< SPI CRC polynomial register"]
pub mod crcpoly;
#[doc = "rcrc (rw) register accessor: < SPI receive CRC register\n\nYou can [`read`](crate::Reg::read) this register and get [`rcrc::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rcrc::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rcrc`] module"]
#[doc(alias = "rcrc")]
pub type Rcrc = crate::Reg<rcrc::RcrcSpec>;
#[doc = "< SPI receive CRC register"]
pub mod rcrc;
#[doc = "tcrc (rw) register accessor: < SPI transmit CRC register\n\nYou can [`read`](crate::Reg::read) this register and get [`tcrc::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tcrc::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tcrc`] module"]
#[doc(alias = "tcrc")]
pub type Tcrc = crate::Reg<tcrc::TcrcSpec>;
#[doc = "< SPI transmit CRC register"]
pub mod tcrc;
