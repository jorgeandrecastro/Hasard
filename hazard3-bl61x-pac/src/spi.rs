#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    config: Config,
    interrupt_state: InterruptState,
    bus_busy: BusBusy,
    _reserved3: [u8; 0x04],
    period_control: PeriodControl,
    period_interval: PeriodInterval,
    ignore_index: IgnoreIndex,
    timeout: Timeout,
    _reserved7: [u8; 0x60],
    fifo_config_0: FifoConfig0,
    fifo_config_1: FifoConfig1,
    data_write: DataWrite,
    data_read: DataRead,
    _reserved11: [u8; 0x6c],
    spi_backup_io_en: SpiBackupIoEn,
}
impl RegisterBlock {
    #[doc = "0x00 - Function configuration register"]
    #[inline(always)]
    pub const fn config(&self) -> &Config {
        &self.config
    }
    #[doc = "0x04 - Interrupt enables, masks and states"]
    #[inline(always)]
    pub const fn interrupt_state(&self) -> &InterruptState {
        &self.interrupt_state
    }
    #[doc = "0x08 - Bus busy state indicator"]
    #[inline(always)]
    pub const fn bus_busy(&self) -> &BusBusy {
        &self.bus_busy
    }
    #[doc = "0x10 - Duration of control signals"]
    #[inline(always)]
    pub const fn period_control(&self) -> &PeriodControl {
        &self.period_control
    }
    #[doc = "0x14 - Interval bitween frames"]
    #[inline(always)]
    pub const fn period_interval(&self) -> &PeriodInterval {
        &self.period_interval
    }
    #[doc = "0x18 - Receive ignore index configuration"]
    #[inline(always)]
    pub const fn ignore_index(&self) -> &IgnoreIndex {
        &self.ignore_index
    }
    #[doc = "0x1c - Slave mode transmit timeout values"]
    #[inline(always)]
    pub const fn timeout(&self) -> &Timeout {
        &self.timeout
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
    #[doc = "0xfc - spi_backup_io_en (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn spi_backup_io_en(&self) -> &SpiBackupIoEn {
        &self.spi_backup_io_en
    }
}
#[doc = "config (rw) register accessor: Function configuration register\n\nYou can [`read`](crate::Reg::read) this register and get [`config::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`config::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@config`] module"]
#[doc(alias = "config")]
pub type Config = crate::Reg<config::ConfigSpec>;
#[doc = "Function configuration register"]
pub mod config;
#[doc = "interrupt_state (rw) register accessor: Interrupt enables, masks and states\n\nYou can [`read`](crate::Reg::read) this register and get [`interrupt_state::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`interrupt_state::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@interrupt_state`] module"]
#[doc(alias = "interrupt_state")]
pub type InterruptState = crate::Reg<interrupt_state::InterruptStateSpec>;
#[doc = "Interrupt enables, masks and states"]
pub mod interrupt_state;
#[doc = "bus_busy (rw) register accessor: Bus busy state indicator\n\nYou can [`read`](crate::Reg::read) this register and get [`bus_busy::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bus_busy::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@bus_busy`] module"]
#[doc(alias = "bus_busy")]
pub type BusBusy = crate::Reg<bus_busy::BusBusySpec>;
#[doc = "Bus busy state indicator"]
pub mod bus_busy;
#[doc = "period_control (rw) register accessor: Duration of control signals\n\nYou can [`read`](crate::Reg::read) this register and get [`period_control::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`period_control::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@period_control`] module"]
#[doc(alias = "period_control")]
pub type PeriodControl = crate::Reg<period_control::PeriodControlSpec>;
#[doc = "Duration of control signals"]
pub mod period_control;
#[doc = "period_interval (rw) register accessor: Interval bitween frames\n\nYou can [`read`](crate::Reg::read) this register and get [`period_interval::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`period_interval::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@period_interval`] module"]
#[doc(alias = "period_interval")]
pub type PeriodInterval = crate::Reg<period_interval::PeriodIntervalSpec>;
#[doc = "Interval bitween frames"]
pub mod period_interval;
#[doc = "ignore_index (rw) register accessor: Receive ignore index configuration\n\nYou can [`read`](crate::Reg::read) this register and get [`ignore_index::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ignore_index::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ignore_index`] module"]
#[doc(alias = "ignore_index")]
pub type IgnoreIndex = crate::Reg<ignore_index::IgnoreIndexSpec>;
#[doc = "Receive ignore index configuration"]
pub mod ignore_index;
#[doc = "timeout (rw) register accessor: Slave mode transmit timeout values\n\nYou can [`read`](crate::Reg::read) this register and get [`timeout::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timeout::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@timeout`] module"]
#[doc(alias = "timeout")]
pub type Timeout = crate::Reg<timeout::TimeoutSpec>;
#[doc = "Slave mode transmit timeout values"]
pub mod timeout;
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
#[doc = "data_write (rw) register accessor: FIFO write data register\n\nYou can [`read`](crate::Reg::read) this register and get [`data_write::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`data_write::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@data_write`] module"]
#[doc(alias = "data_write")]
pub type DataWrite = crate::Reg<data_write::DataWriteSpec>;
#[doc = "FIFO write data register"]
pub mod data_write;
#[doc = "data_read (rw) register accessor: FIFO read data register\n\nYou can [`read`](crate::Reg::read) this register and get [`data_read::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`data_read::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@data_read`] module"]
#[doc(alias = "data_read")]
pub type DataRead = crate::Reg<data_read::DataReadSpec>;
#[doc = "FIFO read data register"]
pub mod data_read;
#[doc = "spi_backup_io_en (rw) register accessor: spi_backup_io_en (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`spi_backup_io_en::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`spi_backup_io_en::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@spi_backup_io_en`] module"]
#[doc(alias = "spi_backup_io_en")]
pub type SpiBackupIoEn = crate::Reg<spi_backup_io_en::SpiBackupIoEnSpec>;
#[doc = "spi_backup_io_en (from bouffalo_sdk lhal)"]
pub mod spi_backup_io_en;
