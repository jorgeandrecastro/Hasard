#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    dma_intstatus: DmaIntstatus,
    dma_inttcstatus: DmaInttcstatus,
    dma_inttcclear: DmaInttcclear,
    dma_interrorstatus: DmaInterrorstatus,
    dma_interrclr: DmaInterrclr,
    dma_rawinttcstatus: DmaRawinttcstatus,
    dma_rawinterrorstatus: DmaRawinterrorstatus,
    dma_enbldchns: DmaEnbldchns,
    dma_softbreq: DmaSoftbreq,
    dma_softsreq: DmaSoftsreq,
    dma_softlbreq: DmaSoftlbreq,
    dma_softlsreq: DmaSoftlsreq,
    dma_top_config: DmaTopConfig,
    dma_sync: DmaSync,
    _reserved14: [u8; 0xc8],
    dma_c0srcaddr: DmaC0srcaddr,
    dma_c0dstaddr: DmaC0dstaddr,
    dma_c0lli: DmaC0lli,
    dma_c0control: DmaC0control,
    dma_c0config: DmaC0config,
    _reserved19: [u8; 0xec],
    dma_c1srcaddr: DmaC1srcaddr,
    dma_c1dstaddr: DmaC1dstaddr,
    dma_c1lli: DmaC1lli,
    dma_c1control: DmaC1control,
    dma_c1config: DmaC1config,
    _reserved24: [u8; 0xec],
    dma_c2srcaddr: DmaC2srcaddr,
    dma_c2dstaddr: DmaC2dstaddr,
    dma_c2lli: DmaC2lli,
    dma_c2control: DmaC2control,
    dma_c2config: DmaC2config,
    _reserved29: [u8; 0xec],
    dma_c3srcaddr: DmaC3srcaddr,
    dma_c3dstaddr: DmaC3dstaddr,
    dma_c3lli: DmaC3lli,
    dma_c3control: DmaC3control,
    dma_c3config: DmaC3config,
}
impl RegisterBlock {
    #[doc = "0x00 - dma_intstatus (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn dma_intstatus(&self) -> &DmaIntstatus {
        &self.dma_intstatus
    }
    #[doc = "0x04 - dma_inttcstatus (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn dma_inttcstatus(&self) -> &DmaInttcstatus {
        &self.dma_inttcstatus
    }
    #[doc = "0x08 - dma_inttcclear (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn dma_inttcclear(&self) -> &DmaInttcclear {
        &self.dma_inttcclear
    }
    #[doc = "0x0c - dma_interrorstatus (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn dma_interrorstatus(&self) -> &DmaInterrorstatus {
        &self.dma_interrorstatus
    }
    #[doc = "0x10 - dma_interrclr (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn dma_interrclr(&self) -> &DmaInterrclr {
        &self.dma_interrclr
    }
    #[doc = "0x14 - dma_rawinttcstatus (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn dma_rawinttcstatus(&self) -> &DmaRawinttcstatus {
        &self.dma_rawinttcstatus
    }
    #[doc = "0x18 - dma_rawinterrorstatus (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn dma_rawinterrorstatus(&self) -> &DmaRawinterrorstatus {
        &self.dma_rawinterrorstatus
    }
    #[doc = "0x1c - dma_enbldchns (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn dma_enbldchns(&self) -> &DmaEnbldchns {
        &self.dma_enbldchns
    }
    #[doc = "0x20 - dma_softbreq (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn dma_softbreq(&self) -> &DmaSoftbreq {
        &self.dma_softbreq
    }
    #[doc = "0x24 - dma_softsreq (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn dma_softsreq(&self) -> &DmaSoftsreq {
        &self.dma_softsreq
    }
    #[doc = "0x28 - dma_softlbreq (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn dma_softlbreq(&self) -> &DmaSoftlbreq {
        &self.dma_softlbreq
    }
    #[doc = "0x2c - dma_softlsreq (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn dma_softlsreq(&self) -> &DmaSoftlsreq {
        &self.dma_softlsreq
    }
    #[doc = "0x30 - dma_top_config (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn dma_top_config(&self) -> &DmaTopConfig {
        &self.dma_top_config
    }
    #[doc = "0x34 - dma_sync (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn dma_sync(&self) -> &DmaSync {
        &self.dma_sync
    }
    #[doc = "0x100 - DMA channel 0 source address (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn dma_c0srcaddr(&self) -> &DmaC0srcaddr {
        &self.dma_c0srcaddr
    }
    #[doc = "0x104 - DMA channel 0 destination address (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn dma_c0dstaddr(&self) -> &DmaC0dstaddr {
        &self.dma_c0dstaddr
    }
    #[doc = "0x108 - DMA channel 0 linked list item (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn dma_c0lli(&self) -> &DmaC0lli {
        &self.dma_c0lli
    }
    #[doc = "0x10c - DMA channel 0 control (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn dma_c0control(&self) -> &DmaC0control {
        &self.dma_c0control
    }
    #[doc = "0x110 - DMA channel 0 configuration (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn dma_c0config(&self) -> &DmaC0config {
        &self.dma_c0config
    }
    #[doc = "0x200 - DMA channel 1 source address (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn dma_c1srcaddr(&self) -> &DmaC1srcaddr {
        &self.dma_c1srcaddr
    }
    #[doc = "0x204 - DMA channel 1 destination address (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn dma_c1dstaddr(&self) -> &DmaC1dstaddr {
        &self.dma_c1dstaddr
    }
    #[doc = "0x208 - DMA channel 1 linked list item (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn dma_c1lli(&self) -> &DmaC1lli {
        &self.dma_c1lli
    }
    #[doc = "0x20c - DMA channel 1 control (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn dma_c1control(&self) -> &DmaC1control {
        &self.dma_c1control
    }
    #[doc = "0x210 - DMA channel 1 configuration (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn dma_c1config(&self) -> &DmaC1config {
        &self.dma_c1config
    }
    #[doc = "0x300 - DMA channel 2 source address (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn dma_c2srcaddr(&self) -> &DmaC2srcaddr {
        &self.dma_c2srcaddr
    }
    #[doc = "0x304 - DMA channel 2 destination address (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn dma_c2dstaddr(&self) -> &DmaC2dstaddr {
        &self.dma_c2dstaddr
    }
    #[doc = "0x308 - DMA channel 2 linked list item (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn dma_c2lli(&self) -> &DmaC2lli {
        &self.dma_c2lli
    }
    #[doc = "0x30c - DMA channel 2 control (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn dma_c2control(&self) -> &DmaC2control {
        &self.dma_c2control
    }
    #[doc = "0x310 - DMA channel 2 configuration (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn dma_c2config(&self) -> &DmaC2config {
        &self.dma_c2config
    }
    #[doc = "0x400 - DMA channel 3 source address (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn dma_c3srcaddr(&self) -> &DmaC3srcaddr {
        &self.dma_c3srcaddr
    }
    #[doc = "0x404 - DMA channel 3 destination address (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn dma_c3dstaddr(&self) -> &DmaC3dstaddr {
        &self.dma_c3dstaddr
    }
    #[doc = "0x408 - DMA channel 3 linked list item (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn dma_c3lli(&self) -> &DmaC3lli {
        &self.dma_c3lli
    }
    #[doc = "0x40c - DMA channel 3 control (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn dma_c3control(&self) -> &DmaC3control {
        &self.dma_c3control
    }
    #[doc = "0x410 - DMA channel 3 configuration (from bouffalo_sdk lhal)"]
    #[inline(always)]
    pub const fn dma_c3config(&self) -> &DmaC3config {
        &self.dma_c3config
    }
}
#[doc = "dma_intstatus (r) register accessor: dma_intstatus (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_intstatus::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma_intstatus`] module"]
#[doc(alias = "dma_intstatus")]
pub type DmaIntstatus = crate::Reg<dma_intstatus::DmaIntstatusSpec>;
#[doc = "dma_intstatus (from bouffalo_sdk lhal)"]
pub mod dma_intstatus;
#[doc = "dma_inttcstatus (r) register accessor: dma_inttcstatus (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_inttcstatus::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma_inttcstatus`] module"]
#[doc(alias = "dma_inttcstatus")]
pub type DmaInttcstatus = crate::Reg<dma_inttcstatus::DmaInttcstatusSpec>;
#[doc = "dma_inttcstatus (from bouffalo_sdk lhal)"]
pub mod dma_inttcstatus;
#[doc = "dma_inttcclear (w) register accessor: dma_inttcclear (from bouffalo_sdk lhal)\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_inttcclear::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma_inttcclear`] module"]
#[doc(alias = "dma_inttcclear")]
pub type DmaInttcclear = crate::Reg<dma_inttcclear::DmaInttcclearSpec>;
#[doc = "dma_inttcclear (from bouffalo_sdk lhal)"]
pub mod dma_inttcclear;
#[doc = "dma_interrorstatus (r) register accessor: dma_interrorstatus (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_interrorstatus::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma_interrorstatus`] module"]
#[doc(alias = "dma_interrorstatus")]
pub type DmaInterrorstatus = crate::Reg<dma_interrorstatus::DmaInterrorstatusSpec>;
#[doc = "dma_interrorstatus (from bouffalo_sdk lhal)"]
pub mod dma_interrorstatus;
#[doc = "dma_interrclr (w) register accessor: dma_interrclr (from bouffalo_sdk lhal)\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_interrclr::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma_interrclr`] module"]
#[doc(alias = "dma_interrclr")]
pub type DmaInterrclr = crate::Reg<dma_interrclr::DmaInterrclrSpec>;
#[doc = "dma_interrclr (from bouffalo_sdk lhal)"]
pub mod dma_interrclr;
#[doc = "dma_rawinttcstatus (r) register accessor: dma_rawinttcstatus (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_rawinttcstatus::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma_rawinttcstatus`] module"]
#[doc(alias = "dma_rawinttcstatus")]
pub type DmaRawinttcstatus = crate::Reg<dma_rawinttcstatus::DmaRawinttcstatusSpec>;
#[doc = "dma_rawinttcstatus (from bouffalo_sdk lhal)"]
pub mod dma_rawinttcstatus;
#[doc = "dma_rawinterrorstatus (r) register accessor: dma_rawinterrorstatus (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_rawinterrorstatus::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma_rawinterrorstatus`] module"]
#[doc(alias = "dma_rawinterrorstatus")]
pub type DmaRawinterrorstatus = crate::Reg<dma_rawinterrorstatus::DmaRawinterrorstatusSpec>;
#[doc = "dma_rawinterrorstatus (from bouffalo_sdk lhal)"]
pub mod dma_rawinterrorstatus;
#[doc = "dma_enbldchns (r) register accessor: dma_enbldchns (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_enbldchns::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma_enbldchns`] module"]
#[doc(alias = "dma_enbldchns")]
pub type DmaEnbldchns = crate::Reg<dma_enbldchns::DmaEnbldchnsSpec>;
#[doc = "dma_enbldchns (from bouffalo_sdk lhal)"]
pub mod dma_enbldchns;
#[doc = "dma_softbreq (rw) register accessor: dma_softbreq (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_softbreq::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_softbreq::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma_softbreq`] module"]
#[doc(alias = "dma_softbreq")]
pub type DmaSoftbreq = crate::Reg<dma_softbreq::DmaSoftbreqSpec>;
#[doc = "dma_softbreq (from bouffalo_sdk lhal)"]
pub mod dma_softbreq;
#[doc = "dma_softsreq (rw) register accessor: dma_softsreq (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_softsreq::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_softsreq::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma_softsreq`] module"]
#[doc(alias = "dma_softsreq")]
pub type DmaSoftsreq = crate::Reg<dma_softsreq::DmaSoftsreqSpec>;
#[doc = "dma_softsreq (from bouffalo_sdk lhal)"]
pub mod dma_softsreq;
#[doc = "dma_softlbreq (rw) register accessor: dma_softlbreq (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_softlbreq::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_softlbreq::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma_softlbreq`] module"]
#[doc(alias = "dma_softlbreq")]
pub type DmaSoftlbreq = crate::Reg<dma_softlbreq::DmaSoftlbreqSpec>;
#[doc = "dma_softlbreq (from bouffalo_sdk lhal)"]
pub mod dma_softlbreq;
#[doc = "dma_softlsreq (rw) register accessor: dma_softlsreq (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_softlsreq::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_softlsreq::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma_softlsreq`] module"]
#[doc(alias = "dma_softlsreq")]
pub type DmaSoftlsreq = crate::Reg<dma_softlsreq::DmaSoftlsreqSpec>;
#[doc = "dma_softlsreq (from bouffalo_sdk lhal)"]
pub mod dma_softlsreq;
#[doc = "dma_top_config (rw) register accessor: dma_top_config (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_top_config::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_top_config::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma_top_config`] module"]
#[doc(alias = "dma_top_config")]
pub type DmaTopConfig = crate::Reg<dma_top_config::DmaTopConfigSpec>;
#[doc = "dma_top_config (from bouffalo_sdk lhal)"]
pub mod dma_top_config;
#[doc = "dma_sync (rw) register accessor: dma_sync (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_sync::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_sync::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma_sync`] module"]
#[doc(alias = "dma_sync")]
pub type DmaSync = crate::Reg<dma_sync::DmaSyncSpec>;
#[doc = "dma_sync (from bouffalo_sdk lhal)"]
pub mod dma_sync;
#[doc = "dma_c0srcaddr (rw) register accessor: DMA channel 0 source address (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_c0srcaddr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_c0srcaddr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma_c0srcaddr`] module"]
#[doc(alias = "dma_c0srcaddr")]
pub type DmaC0srcaddr = crate::Reg<dma_c0srcaddr::DmaC0srcaddrSpec>;
#[doc = "DMA channel 0 source address (from bouffalo_sdk lhal)"]
pub mod dma_c0srcaddr;
#[doc = "dma_c0dstaddr (rw) register accessor: DMA channel 0 destination address (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_c0dstaddr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_c0dstaddr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma_c0dstaddr`] module"]
#[doc(alias = "dma_c0dstaddr")]
pub type DmaC0dstaddr = crate::Reg<dma_c0dstaddr::DmaC0dstaddrSpec>;
#[doc = "DMA channel 0 destination address (from bouffalo_sdk lhal)"]
pub mod dma_c0dstaddr;
#[doc = "dma_c0lli (rw) register accessor: DMA channel 0 linked list item (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_c0lli::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_c0lli::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma_c0lli`] module"]
#[doc(alias = "dma_c0lli")]
pub type DmaC0lli = crate::Reg<dma_c0lli::DmaC0lliSpec>;
#[doc = "DMA channel 0 linked list item (from bouffalo_sdk lhal)"]
pub mod dma_c0lli;
#[doc = "dma_c0control (rw) register accessor: DMA channel 0 control (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_c0control::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_c0control::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma_c0control`] module"]
#[doc(alias = "dma_c0control")]
pub type DmaC0control = crate::Reg<dma_c0control::DmaC0controlSpec>;
#[doc = "DMA channel 0 control (from bouffalo_sdk lhal)"]
pub mod dma_c0control;
#[doc = "dma_c0config (rw) register accessor: DMA channel 0 configuration (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_c0config::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_c0config::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma_c0config`] module"]
#[doc(alias = "dma_c0config")]
pub type DmaC0config = crate::Reg<dma_c0config::DmaC0configSpec>;
#[doc = "DMA channel 0 configuration (from bouffalo_sdk lhal)"]
pub mod dma_c0config;
#[doc = "dma_c1srcaddr (rw) register accessor: DMA channel 1 source address (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_c1srcaddr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_c1srcaddr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma_c1srcaddr`] module"]
#[doc(alias = "dma_c1srcaddr")]
pub type DmaC1srcaddr = crate::Reg<dma_c1srcaddr::DmaC1srcaddrSpec>;
#[doc = "DMA channel 1 source address (from bouffalo_sdk lhal)"]
pub mod dma_c1srcaddr;
#[doc = "dma_c1dstaddr (rw) register accessor: DMA channel 1 destination address (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_c1dstaddr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_c1dstaddr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma_c1dstaddr`] module"]
#[doc(alias = "dma_c1dstaddr")]
pub type DmaC1dstaddr = crate::Reg<dma_c1dstaddr::DmaC1dstaddrSpec>;
#[doc = "DMA channel 1 destination address (from bouffalo_sdk lhal)"]
pub mod dma_c1dstaddr;
#[doc = "dma_c1lli (rw) register accessor: DMA channel 1 linked list item (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_c1lli::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_c1lli::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma_c1lli`] module"]
#[doc(alias = "dma_c1lli")]
pub type DmaC1lli = crate::Reg<dma_c1lli::DmaC1lliSpec>;
#[doc = "DMA channel 1 linked list item (from bouffalo_sdk lhal)"]
pub mod dma_c1lli;
#[doc = "dma_c1control (rw) register accessor: DMA channel 1 control (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_c1control::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_c1control::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma_c1control`] module"]
#[doc(alias = "dma_c1control")]
pub type DmaC1control = crate::Reg<dma_c1control::DmaC1controlSpec>;
#[doc = "DMA channel 1 control (from bouffalo_sdk lhal)"]
pub mod dma_c1control;
#[doc = "dma_c1config (rw) register accessor: DMA channel 1 configuration (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_c1config::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_c1config::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma_c1config`] module"]
#[doc(alias = "dma_c1config")]
pub type DmaC1config = crate::Reg<dma_c1config::DmaC1configSpec>;
#[doc = "DMA channel 1 configuration (from bouffalo_sdk lhal)"]
pub mod dma_c1config;
#[doc = "dma_c2srcaddr (rw) register accessor: DMA channel 2 source address (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_c2srcaddr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_c2srcaddr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma_c2srcaddr`] module"]
#[doc(alias = "dma_c2srcaddr")]
pub type DmaC2srcaddr = crate::Reg<dma_c2srcaddr::DmaC2srcaddrSpec>;
#[doc = "DMA channel 2 source address (from bouffalo_sdk lhal)"]
pub mod dma_c2srcaddr;
#[doc = "dma_c2dstaddr (rw) register accessor: DMA channel 2 destination address (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_c2dstaddr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_c2dstaddr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma_c2dstaddr`] module"]
#[doc(alias = "dma_c2dstaddr")]
pub type DmaC2dstaddr = crate::Reg<dma_c2dstaddr::DmaC2dstaddrSpec>;
#[doc = "DMA channel 2 destination address (from bouffalo_sdk lhal)"]
pub mod dma_c2dstaddr;
#[doc = "dma_c2lli (rw) register accessor: DMA channel 2 linked list item (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_c2lli::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_c2lli::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma_c2lli`] module"]
#[doc(alias = "dma_c2lli")]
pub type DmaC2lli = crate::Reg<dma_c2lli::DmaC2lliSpec>;
#[doc = "DMA channel 2 linked list item (from bouffalo_sdk lhal)"]
pub mod dma_c2lli;
#[doc = "dma_c2control (rw) register accessor: DMA channel 2 control (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_c2control::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_c2control::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma_c2control`] module"]
#[doc(alias = "dma_c2control")]
pub type DmaC2control = crate::Reg<dma_c2control::DmaC2controlSpec>;
#[doc = "DMA channel 2 control (from bouffalo_sdk lhal)"]
pub mod dma_c2control;
#[doc = "dma_c2config (rw) register accessor: DMA channel 2 configuration (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_c2config::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_c2config::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma_c2config`] module"]
#[doc(alias = "dma_c2config")]
pub type DmaC2config = crate::Reg<dma_c2config::DmaC2configSpec>;
#[doc = "DMA channel 2 configuration (from bouffalo_sdk lhal)"]
pub mod dma_c2config;
#[doc = "dma_c3srcaddr (rw) register accessor: DMA channel 3 source address (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_c3srcaddr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_c3srcaddr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma_c3srcaddr`] module"]
#[doc(alias = "dma_c3srcaddr")]
pub type DmaC3srcaddr = crate::Reg<dma_c3srcaddr::DmaC3srcaddrSpec>;
#[doc = "DMA channel 3 source address (from bouffalo_sdk lhal)"]
pub mod dma_c3srcaddr;
#[doc = "dma_c3dstaddr (rw) register accessor: DMA channel 3 destination address (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_c3dstaddr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_c3dstaddr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma_c3dstaddr`] module"]
#[doc(alias = "dma_c3dstaddr")]
pub type DmaC3dstaddr = crate::Reg<dma_c3dstaddr::DmaC3dstaddrSpec>;
#[doc = "DMA channel 3 destination address (from bouffalo_sdk lhal)"]
pub mod dma_c3dstaddr;
#[doc = "dma_c3lli (rw) register accessor: DMA channel 3 linked list item (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_c3lli::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_c3lli::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma_c3lli`] module"]
#[doc(alias = "dma_c3lli")]
pub type DmaC3lli = crate::Reg<dma_c3lli::DmaC3lliSpec>;
#[doc = "DMA channel 3 linked list item (from bouffalo_sdk lhal)"]
pub mod dma_c3lli;
#[doc = "dma_c3control (rw) register accessor: DMA channel 3 control (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_c3control::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_c3control::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma_c3control`] module"]
#[doc(alias = "dma_c3control")]
pub type DmaC3control = crate::Reg<dma_c3control::DmaC3controlSpec>;
#[doc = "DMA channel 3 control (from bouffalo_sdk lhal)"]
pub mod dma_c3control;
#[doc = "dma_c3config (rw) register accessor: DMA channel 3 configuration (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_c3config::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_c3config::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dma_c3config`] module"]
#[doc(alias = "dma_c3config")]
pub type DmaC3config = crate::Reg<dma_c3config::DmaC3configSpec>;
#[doc = "DMA channel 3 configuration (from bouffalo_sdk lhal)"]
pub mod dma_c3config;
