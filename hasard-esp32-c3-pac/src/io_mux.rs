#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    pin_ctrl: PinCtrl,
    gpio: [Gpio; 22],
    _reserved2: [u8; 0xa0],
    date: Date,
}
impl RegisterBlock {
    #[doc = "0x00 - Clock Output Configuration Register"]
    #[inline(always)]
    pub const fn pin_ctrl(&self) -> &PinCtrl {
        &self.pin_ctrl
    }
    #[doc = "0x04..0x5c - IO MUX Configure Register for pad XTAL_32K_P"]
    #[inline(always)]
    pub const fn gpio(&self, n: usize) -> &Gpio {
        &self.gpio[n]
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x04..0x5c - IO MUX Configure Register for pad XTAL_32K_P"]
    #[inline(always)]
    pub fn gpio_iter(&self) -> impl Iterator<Item = &Gpio> {
        self.gpio.iter()
    }
    #[doc = "0xfc - IO MUX Version Control Register"]
    #[inline(always)]
    pub const fn date(&self) -> &Date {
        &self.date
    }
}
#[doc = "PIN_CTRL (rw) register accessor: Clock Output Configuration Register\n\nYou can [`read`](crate::Reg::read) this register and get [`pin_ctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pin_ctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pin_ctrl`] module"]
#[doc(alias = "PIN_CTRL")]
pub type PinCtrl = crate::Reg<pin_ctrl::PinCtrlSpec>;
#[doc = "Clock Output Configuration Register"]
pub mod pin_ctrl;
#[doc = "GPIO (rw) register accessor: IO MUX Configure Register for pad XTAL_32K_P\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@gpio`] module"]
#[doc(alias = "GPIO")]
pub type Gpio = crate::Reg<gpio::GpioSpec>;
#[doc = "IO MUX Configure Register for pad XTAL_32K_P"]
pub mod gpio;
#[doc = "DATE (rw) register accessor: IO MUX Version Control Register\n\nYou can [`read`](crate::Reg::read) this register and get [`date::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`date::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@date`] module"]
#[doc(alias = "DATE")]
pub type Date = crate::Reg<date::DateSpec>;
#[doc = "IO MUX Version Control Register"]
pub mod date;
