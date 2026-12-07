#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    clock: Clock,
    interface_0: Interface0,
    finite_impulse: FiniteImpulse,
    high_pass: HighPass,
    interface_1: Interface1,
    _reserved5: [u8; 0x08],
    pulse_width: PulseWidth,
    _reserved6: [u8; 0x18],
    volume: Volume,
    _reserved7: [u8; 0x24],
    analog_0: Analog0,
    analog_1: Analog1,
    command: Command,
    sample_data: SampleData,
    _reserved11: [u8; 0x10],
    fifo_control: FifoControl,
    fifo_state: FifoState,
    fifo_data: FifoData,
}
impl RegisterBlock {
    #[doc = "0x00 - Peripheral clock control register"]
    #[inline(always)]
    pub const fn clock(&self) -> &Clock {
        &self.clock
    }
    #[doc = "0x04 - Interface control register 0"]
    #[inline(always)]
    pub const fn interface_0(&self) -> &Interface0 {
        &self.interface_0
    }
    #[doc = "0x08 - Finite Impulse Response control"]
    #[inline(always)]
    pub const fn finite_impulse(&self) -> &FiniteImpulse {
        &self.finite_impulse
    }
    #[doc = "0x0c - High-Pass Filter control register"]
    #[inline(always)]
    pub const fn high_pass(&self) -> &HighPass {
        &self.high_pass
    }
    #[doc = "0x10 - Interface control register 1"]
    #[inline(always)]
    pub const fn interface_1(&self) -> &Interface1 {
        &self.interface_1
    }
    #[doc = "0x1c - Pulse-Width Modulator control"]
    #[inline(always)]
    pub const fn pulse_width(&self) -> &PulseWidth {
        &self.pulse_width
    }
    #[doc = "0x38 - Volume control register"]
    #[inline(always)]
    pub const fn volume(&self) -> &Volume {
        &self.volume
    }
    #[doc = "0x60 - Analog signal configuration 0"]
    #[inline(always)]
    pub const fn analog_0(&self) -> &Analog0 {
        &self.analog_0
    }
    #[doc = "0x64 - Analog signal configuration 1"]
    #[inline(always)]
    pub const fn analog_1(&self) -> &Analog1 {
        &self.analog_1
    }
    #[doc = "0x68 - Analog-to-Digital Converter commands"]
    #[inline(always)]
    pub const fn command(&self) -> &Command {
        &self.command
    }
    #[doc = "0x6c - Analog-to-Digital Converter sample output"]
    #[inline(always)]
    pub const fn sample_data(&self) -> &SampleData {
        &self.sample_data
    }
    #[doc = "0x80 - Controls audio input FIFO"]
    #[inline(always)]
    pub const fn fifo_control(&self) -> &FifoControl {
        &self.fifo_control
    }
    #[doc = "0x84 - Gets states of audio input FIFO"]
    #[inline(always)]
    pub const fn fifo_state(&self) -> &FifoState {
        &self.fifo_state
    }
    #[doc = "0x88 - Reads data from audio input FIFO"]
    #[inline(always)]
    pub const fn fifo_data(&self) -> &FifoData {
        &self.fifo_data
    }
}
#[doc = "clock (rw) register accessor: Peripheral clock control register\n\nYou can [`read`](crate::Reg::read) this register and get [`clock::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`clock::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@clock`] module"]
#[doc(alias = "clock")]
pub type Clock = crate::Reg<clock::ClockSpec>;
#[doc = "Peripheral clock control register"]
pub mod clock;
#[doc = "interface_0 (rw) register accessor: Interface control register 0\n\nYou can [`read`](crate::Reg::read) this register and get [`interface_0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`interface_0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@interface_0`] module"]
#[doc(alias = "interface_0")]
pub type Interface0 = crate::Reg<interface_0::Interface0Spec>;
#[doc = "Interface control register 0"]
pub mod interface_0;
#[doc = "finite_impulse (rw) register accessor: Finite Impulse Response control\n\nYou can [`read`](crate::Reg::read) this register and get [`finite_impulse::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`finite_impulse::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@finite_impulse`] module"]
#[doc(alias = "finite_impulse")]
pub type FiniteImpulse = crate::Reg<finite_impulse::FiniteImpulseSpec>;
#[doc = "Finite Impulse Response control"]
pub mod finite_impulse;
#[doc = "high_pass (rw) register accessor: High-Pass Filter control register\n\nYou can [`read`](crate::Reg::read) this register and get [`high_pass::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`high_pass::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@high_pass`] module"]
#[doc(alias = "high_pass")]
pub type HighPass = crate::Reg<high_pass::HighPassSpec>;
#[doc = "High-Pass Filter control register"]
pub mod high_pass;
#[doc = "interface_1 (rw) register accessor: Interface control register 1\n\nYou can [`read`](crate::Reg::read) this register and get [`interface_1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`interface_1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@interface_1`] module"]
#[doc(alias = "interface_1")]
pub type Interface1 = crate::Reg<interface_1::Interface1Spec>;
#[doc = "Interface control register 1"]
pub mod interface_1;
#[doc = "pulse_width (rw) register accessor: Pulse-Width Modulator control\n\nYou can [`read`](crate::Reg::read) this register and get [`pulse_width::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pulse_width::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pulse_width`] module"]
#[doc(alias = "pulse_width")]
pub type PulseWidth = crate::Reg<pulse_width::PulseWidthSpec>;
#[doc = "Pulse-Width Modulator control"]
pub mod pulse_width;
#[doc = "volume (rw) register accessor: Volume control register\n\nYou can [`read`](crate::Reg::read) this register and get [`volume::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`volume::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@volume`] module"]
#[doc(alias = "volume")]
pub type Volume = crate::Reg<volume::VolumeSpec>;
#[doc = "Volume control register"]
pub mod volume;
#[doc = "analog_0 (rw) register accessor: Analog signal configuration 0\n\nYou can [`read`](crate::Reg::read) this register and get [`analog_0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`analog_0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@analog_0`] module"]
#[doc(alias = "analog_0")]
pub type Analog0 = crate::Reg<analog_0::Analog0Spec>;
#[doc = "Analog signal configuration 0"]
pub mod analog_0;
#[doc = "analog_1 (rw) register accessor: Analog signal configuration 1\n\nYou can [`read`](crate::Reg::read) this register and get [`analog_1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`analog_1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@analog_1`] module"]
#[doc(alias = "analog_1")]
pub type Analog1 = crate::Reg<analog_1::Analog1Spec>;
#[doc = "Analog signal configuration 1"]
pub mod analog_1;
#[doc = "command (rw) register accessor: Analog-to-Digital Converter commands\n\nYou can [`read`](crate::Reg::read) this register and get [`command::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`command::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@command`] module"]
#[doc(alias = "command")]
pub type Command = crate::Reg<command::CommandSpec>;
#[doc = "Analog-to-Digital Converter commands"]
pub mod command;
#[doc = "sample_data (rw) register accessor: Analog-to-Digital Converter sample output\n\nYou can [`read`](crate::Reg::read) this register and get [`sample_data::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`sample_data::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@sample_data`] module"]
#[doc(alias = "sample_data")]
pub type SampleData = crate::Reg<sample_data::SampleDataSpec>;
#[doc = "Analog-to-Digital Converter sample output"]
pub mod sample_data;
#[doc = "fifo_control (rw) register accessor: Controls audio input FIFO\n\nYou can [`read`](crate::Reg::read) this register and get [`fifo_control::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`fifo_control::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@fifo_control`] module"]
#[doc(alias = "fifo_control")]
pub type FifoControl = crate::Reg<fifo_control::FifoControlSpec>;
#[doc = "Controls audio input FIFO"]
pub mod fifo_control;
#[doc = "fifo_state (rw) register accessor: Gets states of audio input FIFO\n\nYou can [`read`](crate::Reg::read) this register and get [`fifo_state::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`fifo_state::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@fifo_state`] module"]
#[doc(alias = "fifo_state")]
pub type FifoState = crate::Reg<fifo_state::FifoStateSpec>;
#[doc = "Gets states of audio input FIFO"]
pub mod fifo_state;
#[doc = "fifo_data (rw) register accessor: Reads data from audio input FIFO\n\nYou can [`read`](crate::Reg::read) this register and get [`fifo_data::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`fifo_data::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@fifo_data`] module"]
#[doc(alias = "fifo_data")]
pub type FifoData = crate::Reg<fifo_data::FifoDataSpec>;
#[doc = "Reads data from audio input FIFO"]
pub mod fifo_data;
