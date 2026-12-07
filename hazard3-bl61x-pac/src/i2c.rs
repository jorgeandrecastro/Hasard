#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    config: Config,
    interrupt: Interrupt,
    sub_address: SubAddress,
    bus_busy: BusBusy,
    period_start: PeriodStart,
    period_stop: PeriodStop,
    period_data: PeriodData,
    _reserved7: [u8; 0x64],
    fifo_config_0: FifoConfig0,
    fifo_config_1: FifoConfig1,
    data_write: DataWrite,
    data_read: DataRead,
}
impl RegisterBlock {
    #[doc = "0x00 - Function configuration register"]
    #[inline(always)]
    pub const fn config(&self) -> &Config {
        &self.config
    }
    #[doc = "0x04 - Interrupt enables, states and masks"]
    #[inline(always)]
    pub const fn interrupt(&self) -> &Interrupt {
        &self.interrupt
    }
    #[doc = "0x08 - Register address of slave device"]
    #[inline(always)]
    pub const fn sub_address(&self) -> &SubAddress {
        &self.sub_address
    }
    #[doc = "0x0c - Bus busy state indicator"]
    #[inline(always)]
    pub const fn bus_busy(&self) -> &BusBusy {
        &self.bus_busy
    }
    #[doc = "0x10 - Duration of start phase"]
    #[inline(always)]
    pub const fn period_start(&self) -> &PeriodStart {
        &self.period_start
    }
    #[doc = "0x14 - Duration of stop phase"]
    #[inline(always)]
    pub const fn period_stop(&self) -> &PeriodStop {
        &self.period_stop
    }
    #[doc = "0x18 - Duration of data phase"]
    #[inline(always)]
    pub const fn period_data(&self) -> &PeriodData {
        &self.period_data
    }
    #[doc = "0x80 - FIFO configuration register 0"]
    #[inline(always)]
    pub const fn fifo_config_0(&self) -> &FifoConfig0 {
        &self.fifo_config_0
    }
    #[doc = "0x84 - FIFO configuration register 1"]
    #[inline(always)]
    pub const fn fifo_config_1(&self) -> &FifoConfig1 {
        &self.fifo_config_1
    }
    #[doc = "0x88 - FIFO write data register"]
    #[inline(always)]
    pub const fn data_write(&self) -> &DataWrite {
        &self.data_write
    }
    #[doc = "0x8c - FIFO read data register"]
    #[inline(always)]
    pub const fn data_read(&self) -> &DataRead {
        &self.data_read
    }
}
#[doc = "config (rw) register accessor: Function configuration register\n\nYou can [`read`](crate::Reg::read) this register and get [`config::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`config::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@config`] module"]
#[doc(alias = "config")]
pub type Config = crate::Reg<config::ConfigSpec>;
#[doc = "Function configuration register"]
pub mod config;
#[doc = "interrupt (rw) register accessor: Interrupt enables, states and masks\n\nYou can [`read`](crate::Reg::read) this register and get [`interrupt::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`interrupt::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@interrupt`] module"]
#[doc(alias = "interrupt")]
pub type Interrupt = crate::Reg<interrupt::InterruptSpec>;
#[doc = "Interrupt enables, states and masks"]
pub mod interrupt;
#[doc = "sub_address (rw) register accessor: Register address of slave device\n\nYou can [`read`](crate::Reg::read) this register and get [`sub_address::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`sub_address::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@sub_address`] module"]
#[doc(alias = "sub_address")]
pub type SubAddress = crate::Reg<sub_address::SubAddressSpec>;
#[doc = "Register address of slave device"]
pub mod sub_address;
#[doc = "bus_busy (rw) register accessor: Bus busy state indicator\n\nYou can [`read`](crate::Reg::read) this register and get [`bus_busy::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bus_busy::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@bus_busy`] module"]
#[doc(alias = "bus_busy")]
pub type BusBusy = crate::Reg<bus_busy::BusBusySpec>;
#[doc = "Bus busy state indicator"]
pub mod bus_busy;
#[doc = "period_start (rw) register accessor: Duration of start phase\n\nYou can [`read`](crate::Reg::read) this register and get [`period_start::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`period_start::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@period_start`] module"]
#[doc(alias = "period_start")]
pub type PeriodStart = crate::Reg<period_start::PeriodStartSpec>;
#[doc = "Duration of start phase"]
pub mod period_start;
#[doc = "period_stop (rw) register accessor: Duration of stop phase\n\nYou can [`read`](crate::Reg::read) this register and get [`period_stop::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`period_stop::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@period_stop`] module"]
#[doc(alias = "period_stop")]
pub type PeriodStop = crate::Reg<period_stop::PeriodStopSpec>;
#[doc = "Duration of stop phase"]
pub mod period_stop;
#[doc = "period_data (rw) register accessor: Duration of data phase\n\nYou can [`read`](crate::Reg::read) this register and get [`period_data::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`period_data::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@period_data`] module"]
#[doc(alias = "period_data")]
pub type PeriodData = crate::Reg<period_data::PeriodDataSpec>;
#[doc = "Duration of data phase"]
pub mod period_data;
#[doc = "fifo_config_0 (rw) register accessor: FIFO configuration register 0\n\nYou can [`read`](crate::Reg::read) this register and get [`fifo_config_0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`fifo_config_0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@fifo_config_0`] module"]
#[doc(alias = "fifo_config_0")]
pub type FifoConfig0 = crate::Reg<fifo_config_0::FifoConfig0Spec>;
#[doc = "FIFO configuration register 0"]
pub mod fifo_config_0;
#[doc = "fifo_config_1 (rw) register accessor: FIFO configuration register 1\n\nYou can [`read`](crate::Reg::read) this register and get [`fifo_config_1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`fifo_config_1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@fifo_config_1`] module"]
#[doc(alias = "fifo_config_1")]
pub type FifoConfig1 = crate::Reg<fifo_config_1::FifoConfig1Spec>;
#[doc = "FIFO configuration register 1"]
pub mod fifo_config_1;
#[doc = "data_write (w) register accessor: FIFO write data register\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`data_write::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@data_write`] module"]
#[doc(alias = "data_write")]
pub type DataWrite = crate::Reg<data_write::DataWriteSpec>;
#[doc = "FIFO write data register"]
pub mod data_write;
#[doc = "data_read (r) register accessor: FIFO read data register\n\nYou can [`read`](crate::Reg::read) this register and get [`data_read::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@data_read`] module"]
#[doc(alias = "data_read")]
pub type DataRead = crate::Reg<data_read::DataReadSpec>;
#[doc = "FIFO read data register"]
pub mod data_read;
