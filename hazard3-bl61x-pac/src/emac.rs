#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    mode: Mode,
    interrupt_source: InterruptSource,
    interrupt_mask: InterruptMask,
    backed_gap: BackedGap,
    non_backed_gap_1: NonBackedGap1,
    non_backed_gap_2: NonBackedGap2,
    frame_length: FrameLength,
    collision: Collision,
    transmit_buffer: TransmitBuffer,
    flow_control: FlowControl,
    mii_mode: MiiMode,
    mii_command: MiiCommand,
    mii_address: MiiAddress,
    control_write: ControlWrite,
    control_read: ControlRead,
    mii_state: MiiState,
    mac_address: [MacAddress; 2],
    hash: [Hash; 2],
    transmit_control: TransmitControl,
}
impl RegisterBlock {
    #[doc = "0x00 - Interface enables and configurations"]
    #[inline(always)]
    pub const fn mode(&self) -> &Mode {
        &self.mode
    }
    #[doc = "0x04 - Interrupt source register"]
    #[inline(always)]
    pub const fn interrupt_source(&self) -> &InterruptSource {
        &self.interrupt_source
    }
    #[doc = "0x08 - Interrupt mask register"]
    #[inline(always)]
    pub const fn interrupt_mask(&self) -> &InterruptMask {
        &self.interrupt_mask
    }
    #[doc = "0x0c - Back-to-back inter-packet gap register"]
    #[inline(always)]
    pub const fn backed_gap(&self) -> &BackedGap {
        &self.backed_gap
    }
    #[doc = "0x10 - Non back-to-back inter-packet gap register 1"]
    #[inline(always)]
    pub const fn non_backed_gap_1(&self) -> &NonBackedGap1 {
        &self.non_backed_gap_1
    }
    #[doc = "0x14 - Non back-to-back inter-packet gap register 2"]
    #[inline(always)]
    pub const fn non_backed_gap_2(&self) -> &NonBackedGap2 {
        &self.non_backed_gap_2
    }
    #[doc = "0x18 - Minimum and maximum ethernet frame length"]
    #[inline(always)]
    pub const fn frame_length(&self) -> &FrameLength {
        &self.frame_length
    }
    #[doc = "0x1c - Collision time window and maximum retries"]
    #[inline(always)]
    pub const fn collision(&self) -> &Collision {
        &self.collision
    }
    #[doc = "0x20 - Transmit buffer descriptor"]
    #[inline(always)]
    pub const fn transmit_buffer(&self) -> &TransmitBuffer {
        &self.transmit_buffer
    }
    #[doc = "0x24 - Control frame function register"]
    #[inline(always)]
    pub const fn flow_control(&self) -> &FlowControl {
        &self.flow_control
    }
    #[doc = "0x28 - MII clock divider and premable enable"]
    #[inline(always)]
    pub const fn mii_mode(&self) -> &MiiMode {
        &self.mii_mode
    }
    #[doc = "0x2c - MII control data, read and scan state"]
    #[inline(always)]
    pub const fn mii_command(&self) -> &MiiCommand {
        &self.mii_command
    }
    #[doc = "0x30 - Physical layer bus address"]
    #[inline(always)]
    pub const fn mii_address(&self) -> &MiiAddress {
        &self.mii_address
    }
    #[doc = "0x34 - Write data to MII physcial layer"]
    #[inline(always)]
    pub const fn control_write(&self) -> &ControlWrite {
        &self.control_write
    }
    #[doc = "0x38 - Read data from MII physcial layer"]
    #[inline(always)]
    pub const fn control_read(&self) -> &ControlRead {
        &self.control_read
    }
    #[doc = "0x3c - MII bus and link layer state"]
    #[inline(always)]
    pub const fn mii_state(&self) -> &MiiState {
        &self.mii_state
    }
    #[doc = "0x40..0x48 - Media Access Control address"]
    #[inline(always)]
    pub const fn mac_address(&self, n: usize) -> &MacAddress {
        &self.mac_address[n]
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x40..0x48 - Media Access Control address"]
    #[inline(always)]
    pub fn mac_address_iter(&self) -> impl Iterator<Item = &MacAddress> {
        self.mac_address.iter()
    }
    #[doc = "0x48..0x50 - Hash register"]
    #[inline(always)]
    pub const fn hash(&self, n: usize) -> &Hash {
        &self.hash[n]
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x48..0x50 - Hash register"]
    #[inline(always)]
    pub fn hash_iter(&self) -> impl Iterator<Item = &Hash> {
        self.hash.iter()
    }
    #[doc = "0x50 - Transmit control register"]
    #[inline(always)]
    pub const fn transmit_control(&self) -> &TransmitControl {
        &self.transmit_control
    }
}
#[doc = "mode (rw) register accessor: Interface enables and configurations\n\nYou can [`read`](crate::Reg::read) this register and get [`mode::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mode::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mode`] module"]
#[doc(alias = "mode")]
pub type Mode = crate::Reg<mode::ModeSpec>;
#[doc = "Interface enables and configurations"]
pub mod mode;
#[doc = "interrupt_source (rw) register accessor: Interrupt source register\n\nYou can [`read`](crate::Reg::read) this register and get [`interrupt_source::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`interrupt_source::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@interrupt_source`] module"]
#[doc(alias = "interrupt_source")]
pub type InterruptSource = crate::Reg<interrupt_source::InterruptSourceSpec>;
#[doc = "Interrupt source register"]
pub mod interrupt_source;
#[doc = "interrupt_mask (rw) register accessor: Interrupt mask register\n\nYou can [`read`](crate::Reg::read) this register and get [`interrupt_mask::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`interrupt_mask::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@interrupt_mask`] module"]
#[doc(alias = "interrupt_mask")]
pub type InterruptMask = crate::Reg<interrupt_mask::InterruptMaskSpec>;
#[doc = "Interrupt mask register"]
pub mod interrupt_mask;
#[doc = "backed_gap (rw) register accessor: Back-to-back inter-packet gap register\n\nYou can [`read`](crate::Reg::read) this register and get [`backed_gap::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`backed_gap::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@backed_gap`] module"]
#[doc(alias = "backed_gap")]
pub type BackedGap = crate::Reg<backed_gap::BackedGapSpec>;
#[doc = "Back-to-back inter-packet gap register"]
pub mod backed_gap;
#[doc = "non_backed_gap_1 (rw) register accessor: Non back-to-back inter-packet gap register 1\n\nYou can [`read`](crate::Reg::read) this register and get [`non_backed_gap_1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`non_backed_gap_1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@non_backed_gap_1`] module"]
#[doc(alias = "non_backed_gap_1")]
pub type NonBackedGap1 = crate::Reg<non_backed_gap_1::NonBackedGap1Spec>;
#[doc = "Non back-to-back inter-packet gap register 1"]
pub mod non_backed_gap_1;
#[doc = "non_backed_gap_2 (rw) register accessor: Non back-to-back inter-packet gap register 2\n\nYou can [`read`](crate::Reg::read) this register and get [`non_backed_gap_2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`non_backed_gap_2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@non_backed_gap_2`] module"]
#[doc(alias = "non_backed_gap_2")]
pub type NonBackedGap2 = crate::Reg<non_backed_gap_2::NonBackedGap2Spec>;
#[doc = "Non back-to-back inter-packet gap register 2"]
pub mod non_backed_gap_2;
#[doc = "frame_length (rw) register accessor: Minimum and maximum ethernet frame length\n\nYou can [`read`](crate::Reg::read) this register and get [`frame_length::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`frame_length::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@frame_length`] module"]
#[doc(alias = "frame_length")]
pub type FrameLength = crate::Reg<frame_length::FrameLengthSpec>;
#[doc = "Minimum and maximum ethernet frame length"]
pub mod frame_length;
#[doc = "collision (rw) register accessor: Collision time window and maximum retries\n\nYou can [`read`](crate::Reg::read) this register and get [`collision::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`collision::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@collision`] module"]
#[doc(alias = "collision")]
pub type Collision = crate::Reg<collision::CollisionSpec>;
#[doc = "Collision time window and maximum retries"]
pub mod collision;
#[doc = "transmit_buffer (rw) register accessor: Transmit buffer descriptor\n\nYou can [`read`](crate::Reg::read) this register and get [`transmit_buffer::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`transmit_buffer::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@transmit_buffer`] module"]
#[doc(alias = "transmit_buffer")]
pub type TransmitBuffer = crate::Reg<transmit_buffer::TransmitBufferSpec>;
#[doc = "Transmit buffer descriptor"]
pub mod transmit_buffer;
#[doc = "flow_control (rw) register accessor: Control frame function register\n\nYou can [`read`](crate::Reg::read) this register and get [`flow_control::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`flow_control::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@flow_control`] module"]
#[doc(alias = "flow_control")]
pub type FlowControl = crate::Reg<flow_control::FlowControlSpec>;
#[doc = "Control frame function register"]
pub mod flow_control;
#[doc = "mii_mode (rw) register accessor: MII clock divider and premable enable\n\nYou can [`read`](crate::Reg::read) this register and get [`mii_mode::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mii_mode::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mii_mode`] module"]
#[doc(alias = "mii_mode")]
pub type MiiMode = crate::Reg<mii_mode::MiiModeSpec>;
#[doc = "MII clock divider and premable enable"]
pub mod mii_mode;
#[doc = "mii_command (rw) register accessor: MII control data, read and scan state\n\nYou can [`read`](crate::Reg::read) this register and get [`mii_command::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mii_command::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mii_command`] module"]
#[doc(alias = "mii_command")]
pub type MiiCommand = crate::Reg<mii_command::MiiCommandSpec>;
#[doc = "MII control data, read and scan state"]
pub mod mii_command;
#[doc = "mii_address (rw) register accessor: Physical layer bus address\n\nYou can [`read`](crate::Reg::read) this register and get [`mii_address::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mii_address::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mii_address`] module"]
#[doc(alias = "mii_address")]
pub type MiiAddress = crate::Reg<mii_address::MiiAddressSpec>;
#[doc = "Physical layer bus address"]
pub mod mii_address;
#[doc = "control_write (rw) register accessor: Write data to MII physcial layer\n\nYou can [`read`](crate::Reg::read) this register and get [`control_write::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`control_write::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@control_write`] module"]
#[doc(alias = "control_write")]
pub type ControlWrite = crate::Reg<control_write::ControlWriteSpec>;
#[doc = "Write data to MII physcial layer"]
pub mod control_write;
#[doc = "control_read (rw) register accessor: Read data from MII physcial layer\n\nYou can [`read`](crate::Reg::read) this register and get [`control_read::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`control_read::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@control_read`] module"]
#[doc(alias = "control_read")]
pub type ControlRead = crate::Reg<control_read::ControlReadSpec>;
#[doc = "Read data from MII physcial layer"]
pub mod control_read;
#[doc = "mii_state (rw) register accessor: MII bus and link layer state\n\nYou can [`read`](crate::Reg::read) this register and get [`mii_state::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mii_state::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mii_state`] module"]
#[doc(alias = "mii_state")]
pub type MiiState = crate::Reg<mii_state::MiiStateSpec>;
#[doc = "MII bus and link layer state"]
pub mod mii_state;
#[doc = "mac_address (rw) register accessor: Media Access Control address\n\nYou can [`read`](crate::Reg::read) this register and get [`mac_address::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mac_address::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@mac_address`] module"]
#[doc(alias = "mac_address")]
pub type MacAddress = crate::Reg<mac_address::MacAddressSpec>;
#[doc = "Media Access Control address"]
pub mod mac_address;
#[doc = "hash (rw) register accessor: Hash register\n\nYou can [`read`](crate::Reg::read) this register and get [`hash::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`hash::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@hash`] module"]
#[doc(alias = "hash")]
pub type Hash = crate::Reg<hash::HashSpec>;
#[doc = "Hash register"]
pub mod hash;
#[doc = "transmit_control (rw) register accessor: Transmit control register\n\nYou can [`read`](crate::Reg::read) this register and get [`transmit_control::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`transmit_control::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@transmit_control`] module"]
#[doc(alias = "transmit_control")]
pub type TransmitControl = crate::Reg<transmit_control::TransmitControlSpec>;
#[doc = "Transmit control register"]
pub mod transmit_control;
