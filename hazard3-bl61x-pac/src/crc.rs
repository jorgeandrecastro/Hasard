#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    config: Config,
    input: Input,
    output: Output,
}
impl RegisterBlock {
    #[doc = "0x00 - Configuration register"]
    #[inline(always)]
    pub const fn config(&self) -> &Config {
        &self.config
    }
    #[doc = "0x04 - Data input register"]
    #[inline(always)]
    pub const fn input(&self) -> &Input {
        &self.input
    }
    #[doc = "0x08 - Checksum output register"]
    #[inline(always)]
    pub const fn output(&self) -> &Output {
        &self.output
    }
}
#[doc = "config (rw) register accessor: Configuration register\n\nYou can [`read`](crate::Reg::read) this register and get [`config::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`config::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@config`] module"]
#[doc(alias = "config")]
pub type Config = crate::Reg<config::ConfigSpec>;
#[doc = "Configuration register"]
pub mod config;
#[doc = "input (w) register accessor: Data input register\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`input::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@input`] module"]
#[doc(alias = "input")]
pub type Input = crate::Reg<input::InputSpec>;
#[doc = "Data input register"]
pub mod input;
#[doc = "output (r) register accessor: Checksum output register\n\nYou can [`read`](crate::Reg::read) this register and get [`output::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@output`] module"]
#[doc(alias = "output")]
pub type Output = crate::Reg<output::OutputSpec>;
#[doc = "Checksum output register"]
pub mod output;
