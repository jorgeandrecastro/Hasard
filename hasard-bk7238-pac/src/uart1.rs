#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    config: Config,
    fifo_config: FifoConfig,
    fifo_status: FifoStatus,
    fifo_port: FifoPort,
    intr_enable: IntrEnable,
    intr_status: IntrStatus,
    flow_config: FlowConfig,
    wake_config: WakeConfig,
}
impl RegisterBlock {
    #[doc = "0x00 - config register"]
    #[inline(always)]
    pub const fn config(&self) -> &Config {
        &self.config
    }
    #[doc = "0x04 - fifo_config register"]
    #[inline(always)]
    pub const fn fifo_config(&self) -> &FifoConfig {
        &self.fifo_config
    }
    #[doc = "0x08 - fifo_status register"]
    #[inline(always)]
    pub const fn fifo_status(&self) -> &FifoStatus {
        &self.fifo_status
    }
    #[doc = "0x0c - fifo_port register"]
    #[inline(always)]
    pub const fn fifo_port(&self) -> &FifoPort {
        &self.fifo_port
    }
    #[doc = "0x10 - intr_enable register"]
    #[inline(always)]
    pub const fn intr_enable(&self) -> &IntrEnable {
        &self.intr_enable
    }
    #[doc = "0x14 - intr_status register"]
    #[inline(always)]
    pub const fn intr_status(&self) -> &IntrStatus {
        &self.intr_status
    }
    #[doc = "0x18 - flow_config register"]
    #[inline(always)]
    pub const fn flow_config(&self) -> &FlowConfig {
        &self.flow_config
    }
    #[doc = "0x1c - wake_config register"]
    #[inline(always)]
    pub const fn wake_config(&self) -> &WakeConfig {
        &self.wake_config
    }
}
#[doc = "config (rw) register accessor: config register\n\nYou can [`read`](crate::Reg::read) this register and get [`config::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`config::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@config`] module"]
#[doc(alias = "config")]
pub type Config = crate::Reg<config::ConfigSpec>;
#[doc = "config register"]
pub mod config;
#[doc = "fifo_config (rw) register accessor: fifo_config register\n\nYou can [`read`](crate::Reg::read) this register and get [`fifo_config::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`fifo_config::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@fifo_config`] module"]
#[doc(alias = "fifo_config")]
pub type FifoConfig = crate::Reg<fifo_config::FifoConfigSpec>;
#[doc = "fifo_config register"]
pub mod fifo_config;
#[doc = "fifo_status (rw) register accessor: fifo_status register\n\nYou can [`read`](crate::Reg::read) this register and get [`fifo_status::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`fifo_status::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@fifo_status`] module"]
#[doc(alias = "fifo_status")]
pub type FifoStatus = crate::Reg<fifo_status::FifoStatusSpec>;
#[doc = "fifo_status register"]
pub mod fifo_status;
#[doc = "fifo_port (rw) register accessor: fifo_port register\n\nYou can [`read`](crate::Reg::read) this register and get [`fifo_port::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`fifo_port::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@fifo_port`] module"]
#[doc(alias = "fifo_port")]
pub type FifoPort = crate::Reg<fifo_port::FifoPortSpec>;
#[doc = "fifo_port register"]
pub mod fifo_port;
#[doc = "intr_enable (rw) register accessor: intr_enable register\n\nYou can [`read`](crate::Reg::read) this register and get [`intr_enable::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`intr_enable::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@intr_enable`] module"]
#[doc(alias = "intr_enable")]
pub type IntrEnable = crate::Reg<intr_enable::IntrEnableSpec>;
#[doc = "intr_enable register"]
pub mod intr_enable;
#[doc = "intr_status (rw) register accessor: intr_status register\n\nYou can [`read`](crate::Reg::read) this register and get [`intr_status::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`intr_status::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@intr_status`] module"]
#[doc(alias = "intr_status")]
pub type IntrStatus = crate::Reg<intr_status::IntrStatusSpec>;
#[doc = "intr_status register"]
pub mod intr_status;
#[doc = "flow_config (rw) register accessor: flow_config register\n\nYou can [`read`](crate::Reg::read) this register and get [`flow_config::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`flow_config::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@flow_config`] module"]
#[doc(alias = "flow_config")]
pub type FlowConfig = crate::Reg<flow_config::FlowConfigSpec>;
#[doc = "flow_config register"]
pub mod flow_config;
#[doc = "wake_config (rw) register accessor: wake_config register\n\nYou can [`read`](crate::Reg::read) this register and get [`wake_config::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wake_config::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@wake_config`] module"]
#[doc(alias = "wake_config")]
pub type WakeConfig = crate::Reg<wake_config::WakeConfigSpec>;
#[doc = "wake_config register"]
pub mod wake_config;
