#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    gpadc_config: GpadcConfig,
    gpadc_dma_read: GpadcDmaRead,
    _reserved2: [u8; 0x38],
    gpdac_config: GpdacConfig,
    gpdac_dma_config: GpdacDmaConfig,
    gpdac_dma_write: GpdacDmaWrite,
    gpdac_fifo_state: GpdacFifoState,
}
impl RegisterBlock {
    #[doc = "0x00 - Generic Analog-to-Digital Converter register"]
    #[inline(always)]
    pub const fn gpadc_config(&self) -> &GpadcConfig {
        &self.gpadc_config
    }
    #[doc = "0x04 - DMA data output of Generic Analog-to-Digital Converter"]
    #[inline(always)]
    pub const fn gpadc_dma_read(&self) -> &GpadcDmaRead {
        &self.gpadc_dma_read
    }
    #[doc = "0x40 - Generic Digital-to-Analog Converter register"]
    #[inline(always)]
    pub const fn gpdac_config(&self) -> &GpdacConfig {
        &self.gpdac_config
    }
    #[doc = "0x44 - Digital-to-Analog Converter DMA configuration"]
    #[inline(always)]
    pub const fn gpdac_dma_config(&self) -> &GpdacDmaConfig {
        &self.gpdac_dma_config
    }
    #[doc = "0x48 - DMA data input of Generic Digital-to-Analog Converter"]
    #[inline(always)]
    pub const fn gpdac_dma_write(&self) -> &GpdacDmaWrite {
        &self.gpdac_dma_write
    }
    #[doc = "0x4c - Transmit FIFO state of Generic Digital-to-Analog Converter"]
    #[inline(always)]
    pub const fn gpdac_fifo_state(&self) -> &GpdacFifoState {
        &self.gpdac_fifo_state
    }
}
#[doc = "gpadc_config (rw) register accessor: Generic Analog-to-Digital Converter register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpadc_config::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpadc_config::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpadc_config`] module"]
#[doc(alias = "gpadc_config")]
pub type GpadcConfig = crate::Reg<gpadc_config::GpadcConfigSpec>;
#[doc = "Generic Analog-to-Digital Converter register"]
pub mod gpadc_config;
#[doc = "gpadc_dma_read (rw) register accessor: DMA data output of Generic Analog-to-Digital Converter\n\nYou can [`read`](crate::Reg::read) this register and get [`gpadc_dma_read::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpadc_dma_read::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpadc_dma_read`] module"]
#[doc(alias = "gpadc_dma_read")]
pub type GpadcDmaRead = crate::Reg<gpadc_dma_read::GpadcDmaReadSpec>;
#[doc = "DMA data output of Generic Analog-to-Digital Converter"]
pub mod gpadc_dma_read;
#[doc = "gpdac_config (rw) register accessor: Generic Digital-to-Analog Converter register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpdac_config::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpdac_config::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpdac_config`] module"]
#[doc(alias = "gpdac_config")]
pub type GpdacConfig = crate::Reg<gpdac_config::GpdacConfigSpec>;
#[doc = "Generic Digital-to-Analog Converter register"]
pub mod gpdac_config;
#[doc = "gpdac_dma_config (rw) register accessor: Digital-to-Analog Converter DMA configuration\n\nYou can [`read`](crate::Reg::read) this register and get [`gpdac_dma_config::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpdac_dma_config::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpdac_dma_config`] module"]
#[doc(alias = "gpdac_dma_config")]
pub type GpdacDmaConfig = crate::Reg<gpdac_dma_config::GpdacDmaConfigSpec>;
#[doc = "Digital-to-Analog Converter DMA configuration"]
pub mod gpdac_dma_config;
#[doc = "gpdac_dma_write (rw) register accessor: DMA data input of Generic Digital-to-Analog Converter\n\nYou can [`read`](crate::Reg::read) this register and get [`gpdac_dma_write::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpdac_dma_write::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpdac_dma_write`] module"]
#[doc(alias = "gpdac_dma_write")]
pub type GpdacDmaWrite = crate::Reg<gpdac_dma_write::GpdacDmaWriteSpec>;
#[doc = "DMA data input of Generic Digital-to-Analog Converter"]
pub mod gpdac_dma_write;
#[doc = "gpdac_fifo_state (rw) register accessor: Transmit FIFO state of Generic Digital-to-Analog Converter\n\nYou can [`read`](crate::Reg::read) this register and get [`gpdac_fifo_state::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpdac_fifo_state::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpdac_fifo_state`] module"]
#[doc(alias = "gpdac_fifo_state")]
pub type GpdacFifoState = crate::Reg<gpdac_fifo_state::GpdacFifoStateSpec>;
#[doc = "Transmit FIFO state of Generic Digital-to-Analog Converter"]
pub mod gpdac_fifo_state;
