#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    operate_sw: OperateSw,
    data_sw_flash: DataSwFlash,
    data_flash_sw: DataFlashSw,
    _reserved3: [u8; 0x04],
    rdid_data_flash: RdidDataFlash,
    sr_data_crc_cnt: SrDataCrcCnt,
    _reserved5: [u8; 0x04],
    conf: Conf,
    _reserved6: [u8; 0x04],
    pw_conf: PwConf,
}
impl RegisterBlock {
    #[doc = "0x00 - operate_sw register"]
    #[inline(always)]
    pub const fn operate_sw(&self) -> &OperateSw {
        &self.operate_sw
    }
    #[doc = "0x04 - data_sw_flash register"]
    #[inline(always)]
    pub const fn data_sw_flash(&self) -> &DataSwFlash {
        &self.data_sw_flash
    }
    #[doc = "0x08 - data_flash_sw register"]
    #[inline(always)]
    pub const fn data_flash_sw(&self) -> &DataFlashSw {
        &self.data_flash_sw
    }
    #[doc = "0x10 - rdid_data_flash register"]
    #[inline(always)]
    pub const fn rdid_data_flash(&self) -> &RdidDataFlash {
        &self.rdid_data_flash
    }
    #[doc = "0x14 - sr_data_crc_cnt register"]
    #[inline(always)]
    pub const fn sr_data_crc_cnt(&self) -> &SrDataCrcCnt {
        &self.sr_data_crc_cnt
    }
    #[doc = "0x1c - conf register"]
    #[inline(always)]
    pub const fn conf(&self) -> &Conf {
        &self.conf
    }
    #[doc = "0x24 - pw_conf register"]
    #[inline(always)]
    pub const fn pw_conf(&self) -> &PwConf {
        &self.pw_conf
    }
}
#[doc = "operate_sw (rw) register accessor: operate_sw register\n\nYou can [`read`](crate::Reg::read) this register and get [`operate_sw::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`operate_sw::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@operate_sw`] module"]
#[doc(alias = "operate_sw")]
pub type OperateSw = crate::Reg<operate_sw::OperateSwSpec>;
#[doc = "operate_sw register"]
pub mod operate_sw;
#[doc = "data_sw_flash (rw) register accessor: data_sw_flash register\n\nYou can [`read`](crate::Reg::read) this register and get [`data_sw_flash::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`data_sw_flash::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@data_sw_flash`] module"]
#[doc(alias = "data_sw_flash")]
pub type DataSwFlash = crate::Reg<data_sw_flash::DataSwFlashSpec>;
#[doc = "data_sw_flash register"]
pub mod data_sw_flash;
#[doc = "data_flash_sw (rw) register accessor: data_flash_sw register\n\nYou can [`read`](crate::Reg::read) this register and get [`data_flash_sw::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`data_flash_sw::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@data_flash_sw`] module"]
#[doc(alias = "data_flash_sw")]
pub type DataFlashSw = crate::Reg<data_flash_sw::DataFlashSwSpec>;
#[doc = "data_flash_sw register"]
pub mod data_flash_sw;
#[doc = "rdid_data_flash (rw) register accessor: rdid_data_flash register\n\nYou can [`read`](crate::Reg::read) this register and get [`rdid_data_flash::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rdid_data_flash::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@rdid_data_flash`] module"]
#[doc(alias = "rdid_data_flash")]
pub type RdidDataFlash = crate::Reg<rdid_data_flash::RdidDataFlashSpec>;
#[doc = "rdid_data_flash register"]
pub mod rdid_data_flash;
#[doc = "sr_data_crc_cnt (rw) register accessor: sr_data_crc_cnt register\n\nYou can [`read`](crate::Reg::read) this register and get [`sr_data_crc_cnt::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`sr_data_crc_cnt::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@sr_data_crc_cnt`] module"]
#[doc(alias = "sr_data_crc_cnt")]
pub type SrDataCrcCnt = crate::Reg<sr_data_crc_cnt::SrDataCrcCntSpec>;
#[doc = "sr_data_crc_cnt register"]
pub mod sr_data_crc_cnt;
#[doc = "conf (rw) register accessor: conf register\n\nYou can [`read`](crate::Reg::read) this register and get [`conf::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`conf::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@conf`] module"]
#[doc(alias = "conf")]
pub type Conf = crate::Reg<conf::ConfSpec>;
#[doc = "conf register"]
pub mod conf;
#[doc = "pw_conf (rw) register accessor: pw_conf register\n\nYou can [`read`](crate::Reg::read) this register and get [`pw_conf::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pw_conf::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pw_conf`] module"]
#[doc(alias = "pw_conf")]
pub type PwConf = crate::Reg<pw_conf::PwConfSpec>;
#[doc = "pw_conf register"]
pub mod pw_conf;
