//! Reset and clock controller support for CH32V203.

const RCC_BASE: usize = 0x4002_1000;
const RCC_APB2PCENR: *mut u32 = (RCC_BASE + 0x18) as *mut u32;

/// Enable the GPIOA peripheral clock.
pub fn enable_gpioa() {
    unsafe {
        let mut value = core::ptr::read_volatile(RCC_APB2PCENR);
        value |= 1 << 2;
        core::ptr::write_volatile(RCC_APB2PCENR, value);
    }
}

/// Enable the GPIOC peripheral clock.
pub fn enable_gpioc() {
    unsafe {
        let mut value = core::ptr::read_volatile(RCC_APB2PCENR);
        value |= 1 << 4;
        core::ptr::write_volatile(RCC_APB2PCENR, value);
    }
}
