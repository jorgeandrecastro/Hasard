//! Reset and clock controller support for CH32V203.

/// Enable the GPIOA peripheral clock.
pub fn enable_gpioa() {
    let rcc = crate::pac::RCC;
    rcc.apb2pcenr().modify(|v| v.set_iopaen(true));
}

/// Enable the GPIOB peripheral clock.
pub fn enable_gpiob() {
    let rcc = crate::pac::RCC;
    rcc.apb2pcenr().modify(|v| v.set_iopben(true));
}

/// Enable the GPIOC peripheral clock.
pub fn enable_gpioc() {
    let rcc = crate::pac::RCC;
    rcc.apb2pcenr().modify(|v| v.set_iopcen(true));
}

/// Enable the GPIOD peripheral clock.
pub fn enable_gpiod() {
    let rcc = crate::pac::RCC;
    rcc.apb2pcenr().modify(|v| v.set_iopden(true));
}

/// Enable the I2C1 peripheral clock.
pub fn enable_i2c1() {
    let rcc = crate::pac::RCC;
    rcc.apb1pcenr().modify(|v| v.set_i2c1en(true));
}

/// Enable the I2C2 peripheral clock.
pub fn enable_i2c2() {
    let rcc = crate::pac::RCC;
    rcc.apb1pcenr().modify(|v| v.set_i2c2en(true));
}

/// Enable the USART1 peripheral clock.
pub fn enable_usart1() {
    let rcc = crate::pac::RCC;
    rcc.apb2pcenr().modify(|v| v.set_usart1en(true));
}

/// Enable the AFIO peripheral clock.
pub fn enable_afio() {
    let rcc = crate::pac::RCC;
    rcc.apb2pcenr().modify(|v| v.set_afioen(true));
}

/// Enable the ADC1 peripheral clock.
pub fn enable_adc1() {
    let rcc = crate::pac::RCC;
    rcc.apb2pcenr().modify(|v| v.set_adc1en(true));
}

/// Set the ADC prescaler (PCLK2 divided by 2/4/6/8).
pub fn set_adc_prescaler(div: crate::pac::rcc::vals::Adcpre) {
    let rcc = crate::pac::RCC;
    rcc.cfgr0().modify(|v| v.set_adcpre(div));
}

/// Enable the SPI1 peripheral clock.
pub fn enable_spi1() {
    let rcc = crate::pac::RCC;
    rcc.apb2pcenr().modify(|v| v.set_spi1en(true));
}

/// Enable the SPI2 peripheral clock.
pub fn enable_spi2() {
    let rcc = crate::pac::RCC;
    rcc.apb1pcenr().modify(|v| v.set_spi2en(true));
}

/// Enable TIM1 peripheral clock.
pub fn enable_tim1() {
    let rcc = crate::pac::RCC;
    rcc.apb2pcenr().modify(|v| v.set_tim1en(true));
}

/// Enable TIM2 peripheral clock.
pub fn enable_tim2() {
    let rcc = crate::pac::RCC;
    rcc.apb1pcenr().modify(|v| v.set_tim2en(true));
}

/// Enable TIM3 peripheral clock.
pub fn enable_tim3() {
    let rcc = crate::pac::RCC;
    rcc.apb1pcenr().modify(|v| v.set_tim3en(true));
}

/// Enable TIM4 peripheral clock.
pub fn enable_tim4() {
    let rcc = crate::pac::RCC;
    rcc.apb1pcenr().modify(|v| v.set_tim4en(true));
}

/// Enable DMA1 peripheral clock.
pub fn enable_dma1() {
    let rcc = crate::pac::RCC;
    rcc.ahbpcenr().modify(|v| v.set_dma1en(true));
}

/// Enable CRC peripheral clock.
pub fn enable_crc() {
    let rcc = crate::pac::RCC;
    rcc.ahbpcenr().modify(|v| v.set_crcen(true));
}

/// Enable the internal low-speed oscillator (LSI, ~128 kHz) and wait until ready.
pub fn enable_lsi() {
    let rcc = crate::pac::RCC;
    rcc.rstsckr().modify(|v| v.set_lsion(true));
    while !rcc.rstsckr().read().lsirdy() {}
}

/// Reset cause flags from RCC_RSTSCKR.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ResetCause {
    pub pin: bool,
    pub por: bool,
    pub software: bool,
    pub iwdg: bool,
    pub wwdg: bool,
    pub low_power: bool,
}

/// Read reset cause flags (does not clear them).
pub fn reset_cause() -> ResetCause {
    let v = crate::pac::RCC.rstsckr().read();
    ResetCause {
        pin: v.pinrstf(),
        por: v.porrstf(),
        software: v.sftrstf(),
        iwdg: v.iwdgrstf(),
        wwdg: v.wwdgrstf(),
        low_power: v.lpwrrstf(),
    }
}

/// Clear reset cause flags.
pub fn clear_reset_cause() {
    crate::pac::RCC.rstsckr().modify(|v| v.set_rmvf(true));
}

