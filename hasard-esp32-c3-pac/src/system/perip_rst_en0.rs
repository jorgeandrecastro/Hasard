#[doc = "Register `PERIP_RST_EN0` reader"]
pub type R = crate::R<PeripRstEn0Spec>;
#[doc = "Register `PERIP_RST_EN0` writer"]
pub type W = crate::W<PeripRstEn0Spec>;
#[doc = "Field `TIMERS_RST` reader - reg_timers_rst"]
pub type TimersRstR = crate::BitReader;
#[doc = "Field `TIMERS_RST` writer - reg_timers_rst"]
pub type TimersRstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SPI01_RST` reader - reg_spi01_rst"]
pub type Spi01RstR = crate::BitReader;
#[doc = "Field `SPI01_RST` writer - reg_spi01_rst"]
pub type Spi01RstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `UART_RST` reader - reg_uart_rst"]
pub type UartRstR = crate::BitReader;
#[doc = "Field `UART_RST` writer - reg_uart_rst"]
pub type UartRstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `WDG_RST` reader - reg_wdg_rst"]
pub type WdgRstR = crate::BitReader;
#[doc = "Field `WDG_RST` writer - reg_wdg_rst"]
pub type WdgRstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `I2S0_RST` reader - reg_i2s0_rst"]
pub type I2s0RstR = crate::BitReader;
#[doc = "Field `I2S0_RST` writer - reg_i2s0_rst"]
pub type I2s0RstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `UART1_RST` reader - reg_uart1_rst"]
pub type Uart1RstR = crate::BitReader;
#[doc = "Field `UART1_RST` writer - reg_uart1_rst"]
pub type Uart1RstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SPI2_RST` reader - reg_spi2_rst"]
pub type Spi2RstR = crate::BitReader;
#[doc = "Field `SPI2_RST` writer - reg_spi2_rst"]
pub type Spi2RstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `I2C_EXT0_RST` reader - reg_ext0_rst"]
pub type I2cExt0RstR = crate::BitReader;
#[doc = "Field `I2C_EXT0_RST` writer - reg_ext0_rst"]
pub type I2cExt0RstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `UHCI0_RST` reader - reg_uhci0_rst"]
pub type Uhci0RstR = crate::BitReader;
#[doc = "Field `UHCI0_RST` writer - reg_uhci0_rst"]
pub type Uhci0RstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RMT_RST` reader - reg_rmt_rst"]
pub type RmtRstR = crate::BitReader;
#[doc = "Field `RMT_RST` writer - reg_rmt_rst"]
pub type RmtRstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PCNT_RST` reader - reg_pcnt_rst"]
pub type PcntRstR = crate::BitReader;
#[doc = "Field `PCNT_RST` writer - reg_pcnt_rst"]
pub type PcntRstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `LEDC_RST` reader - reg_ledc_rst"]
pub type LedcRstR = crate::BitReader;
#[doc = "Field `LEDC_RST` writer - reg_ledc_rst"]
pub type LedcRstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `UHCI1_RST` reader - reg_uhci1_rst"]
pub type Uhci1RstR = crate::BitReader;
#[doc = "Field `UHCI1_RST` writer - reg_uhci1_rst"]
pub type Uhci1RstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `TIMERGROUP_RST` reader - reg_timergroup_rst"]
pub type TimergroupRstR = crate::BitReader;
#[doc = "Field `TIMERGROUP_RST` writer - reg_timergroup_rst"]
pub type TimergroupRstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `EFUSE_RST` reader - reg_efuse_rst"]
pub type EfuseRstR = crate::BitReader;
#[doc = "Field `EFUSE_RST` writer - reg_efuse_rst"]
pub type EfuseRstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `TIMERGROUP1_RST` reader - reg_timergroup1_rst"]
pub type Timergroup1RstR = crate::BitReader;
#[doc = "Field `TIMERGROUP1_RST` writer - reg_timergroup1_rst"]
pub type Timergroup1RstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SPI3_RST` reader - reg_spi3_rst"]
pub type Spi3RstR = crate::BitReader;
#[doc = "Field `SPI3_RST` writer - reg_spi3_rst"]
pub type Spi3RstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PWM0_RST` reader - reg_pwm0_rst"]
pub type Pwm0RstR = crate::BitReader;
#[doc = "Field `PWM0_RST` writer - reg_pwm0_rst"]
pub type Pwm0RstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `EXT1_RST` reader - reg_ext1_rst"]
pub type Ext1RstR = crate::BitReader;
#[doc = "Field `EXT1_RST` writer - reg_ext1_rst"]
pub type Ext1RstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `TWAI_RST` reader - reg_can_rst"]
pub type TwaiRstR = crate::BitReader;
#[doc = "Field `TWAI_RST` writer - reg_can_rst"]
pub type TwaiRstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PWM1_RST` reader - reg_pwm1_rst"]
pub type Pwm1RstR = crate::BitReader;
#[doc = "Field `PWM1_RST` writer - reg_pwm1_rst"]
pub type Pwm1RstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `I2S1_RST` reader - reg_i2s1_rst"]
pub type I2s1RstR = crate::BitReader;
#[doc = "Field `I2S1_RST` writer - reg_i2s1_rst"]
pub type I2s1RstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SPI2_DMA_RST` reader - reg_spi2_dma_rst"]
pub type Spi2DmaRstR = crate::BitReader;
#[doc = "Field `SPI2_DMA_RST` writer - reg_spi2_dma_rst"]
pub type Spi2DmaRstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `USB_DEVICE_RST` reader - reg_usb_device_rst"]
pub type UsbDeviceRstR = crate::BitReader;
#[doc = "Field `USB_DEVICE_RST` writer - reg_usb_device_rst"]
pub type UsbDeviceRstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `UART_MEM_RST` reader - reg_uart_mem_rst"]
pub type UartMemRstR = crate::BitReader;
#[doc = "Field `UART_MEM_RST` writer - reg_uart_mem_rst"]
pub type UartMemRstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PWM2_RST` reader - reg_pwm2_rst"]
pub type Pwm2RstR = crate::BitReader;
#[doc = "Field `PWM2_RST` writer - reg_pwm2_rst"]
pub type Pwm2RstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PWM3_RST` reader - reg_pwm3_rst"]
pub type Pwm3RstR = crate::BitReader;
#[doc = "Field `PWM3_RST` writer - reg_pwm3_rst"]
pub type Pwm3RstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SPI3_DMA_RST` reader - reg_spi3_dma_rst"]
pub type Spi3DmaRstR = crate::BitReader;
#[doc = "Field `SPI3_DMA_RST` writer - reg_spi3_dma_rst"]
pub type Spi3DmaRstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `APB_SARADC_RST` reader - reg_apb_saradc_rst"]
pub type ApbSaradcRstR = crate::BitReader;
#[doc = "Field `APB_SARADC_RST` writer - reg_apb_saradc_rst"]
pub type ApbSaradcRstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SYSTIMER_RST` reader - reg_systimer_rst"]
pub type SystimerRstR = crate::BitReader;
#[doc = "Field `SYSTIMER_RST` writer - reg_systimer_rst"]
pub type SystimerRstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ADC2_ARB_RST` reader - reg_adc2_arb_rst"]
pub type Adc2ArbRstR = crate::BitReader;
#[doc = "Field `ADC2_ARB_RST` writer - reg_adc2_arb_rst"]
pub type Adc2ArbRstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SPI4_RST` reader - reg_spi4_rst"]
pub type Spi4RstR = crate::BitReader;
#[doc = "Field `SPI4_RST` writer - reg_spi4_rst"]
pub type Spi4RstW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - reg_timers_rst"]
    #[inline(always)]
    pub fn timers_rst(&self) -> TimersRstR {
        TimersRstR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - reg_spi01_rst"]
    #[inline(always)]
    pub fn spi01_rst(&self) -> Spi01RstR {
        Spi01RstR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - reg_uart_rst"]
    #[inline(always)]
    pub fn uart_rst(&self) -> UartRstR {
        UartRstR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - reg_wdg_rst"]
    #[inline(always)]
    pub fn wdg_rst(&self) -> WdgRstR {
        WdgRstR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - reg_i2s0_rst"]
    #[inline(always)]
    pub fn i2s0_rst(&self) -> I2s0RstR {
        I2s0RstR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - reg_uart1_rst"]
    #[inline(always)]
    pub fn uart1_rst(&self) -> Uart1RstR {
        Uart1RstR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - reg_spi2_rst"]
    #[inline(always)]
    pub fn spi2_rst(&self) -> Spi2RstR {
        Spi2RstR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - reg_ext0_rst"]
    #[inline(always)]
    pub fn i2c_ext0_rst(&self) -> I2cExt0RstR {
        I2cExt0RstR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - reg_uhci0_rst"]
    #[inline(always)]
    pub fn uhci0_rst(&self) -> Uhci0RstR {
        Uhci0RstR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - reg_rmt_rst"]
    #[inline(always)]
    pub fn rmt_rst(&self) -> RmtRstR {
        RmtRstR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - reg_pcnt_rst"]
    #[inline(always)]
    pub fn pcnt_rst(&self) -> PcntRstR {
        PcntRstR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - reg_ledc_rst"]
    #[inline(always)]
    pub fn ledc_rst(&self) -> LedcRstR {
        LedcRstR::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - reg_uhci1_rst"]
    #[inline(always)]
    pub fn uhci1_rst(&self) -> Uhci1RstR {
        Uhci1RstR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - reg_timergroup_rst"]
    #[inline(always)]
    pub fn timergroup_rst(&self) -> TimergroupRstR {
        TimergroupRstR::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - reg_efuse_rst"]
    #[inline(always)]
    pub fn efuse_rst(&self) -> EfuseRstR {
        EfuseRstR::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - reg_timergroup1_rst"]
    #[inline(always)]
    pub fn timergroup1_rst(&self) -> Timergroup1RstR {
        Timergroup1RstR::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - reg_spi3_rst"]
    #[inline(always)]
    pub fn spi3_rst(&self) -> Spi3RstR {
        Spi3RstR::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - reg_pwm0_rst"]
    #[inline(always)]
    pub fn pwm0_rst(&self) -> Pwm0RstR {
        Pwm0RstR::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - reg_ext1_rst"]
    #[inline(always)]
    pub fn ext1_rst(&self) -> Ext1RstR {
        Ext1RstR::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - reg_can_rst"]
    #[inline(always)]
    pub fn twai_rst(&self) -> TwaiRstR {
        TwaiRstR::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - reg_pwm1_rst"]
    #[inline(always)]
    pub fn pwm1_rst(&self) -> Pwm1RstR {
        Pwm1RstR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - reg_i2s1_rst"]
    #[inline(always)]
    pub fn i2s1_rst(&self) -> I2s1RstR {
        I2s1RstR::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - reg_spi2_dma_rst"]
    #[inline(always)]
    pub fn spi2_dma_rst(&self) -> Spi2DmaRstR {
        Spi2DmaRstR::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - reg_usb_device_rst"]
    #[inline(always)]
    pub fn usb_device_rst(&self) -> UsbDeviceRstR {
        UsbDeviceRstR::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - reg_uart_mem_rst"]
    #[inline(always)]
    pub fn uart_mem_rst(&self) -> UartMemRstR {
        UartMemRstR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - reg_pwm2_rst"]
    #[inline(always)]
    pub fn pwm2_rst(&self) -> Pwm2RstR {
        Pwm2RstR::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - reg_pwm3_rst"]
    #[inline(always)]
    pub fn pwm3_rst(&self) -> Pwm3RstR {
        Pwm3RstR::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - reg_spi3_dma_rst"]
    #[inline(always)]
    pub fn spi3_dma_rst(&self) -> Spi3DmaRstR {
        Spi3DmaRstR::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - reg_apb_saradc_rst"]
    #[inline(always)]
    pub fn apb_saradc_rst(&self) -> ApbSaradcRstR {
        ApbSaradcRstR::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - reg_systimer_rst"]
    #[inline(always)]
    pub fn systimer_rst(&self) -> SystimerRstR {
        SystimerRstR::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - reg_adc2_arb_rst"]
    #[inline(always)]
    pub fn adc2_arb_rst(&self) -> Adc2ArbRstR {
        Adc2ArbRstR::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - reg_spi4_rst"]
    #[inline(always)]
    pub fn spi4_rst(&self) -> Spi4RstR {
        Spi4RstR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - reg_timers_rst"]
    #[inline(always)]
    pub fn timers_rst(&mut self) -> TimersRstW<'_, PeripRstEn0Spec> {
        TimersRstW::new(self, 0)
    }
    #[doc = "Bit 1 - reg_spi01_rst"]
    #[inline(always)]
    pub fn spi01_rst(&mut self) -> Spi01RstW<'_, PeripRstEn0Spec> {
        Spi01RstW::new(self, 1)
    }
    #[doc = "Bit 2 - reg_uart_rst"]
    #[inline(always)]
    pub fn uart_rst(&mut self) -> UartRstW<'_, PeripRstEn0Spec> {
        UartRstW::new(self, 2)
    }
    #[doc = "Bit 3 - reg_wdg_rst"]
    #[inline(always)]
    pub fn wdg_rst(&mut self) -> WdgRstW<'_, PeripRstEn0Spec> {
        WdgRstW::new(self, 3)
    }
    #[doc = "Bit 4 - reg_i2s0_rst"]
    #[inline(always)]
    pub fn i2s0_rst(&mut self) -> I2s0RstW<'_, PeripRstEn0Spec> {
        I2s0RstW::new(self, 4)
    }
    #[doc = "Bit 5 - reg_uart1_rst"]
    #[inline(always)]
    pub fn uart1_rst(&mut self) -> Uart1RstW<'_, PeripRstEn0Spec> {
        Uart1RstW::new(self, 5)
    }
    #[doc = "Bit 6 - reg_spi2_rst"]
    #[inline(always)]
    pub fn spi2_rst(&mut self) -> Spi2RstW<'_, PeripRstEn0Spec> {
        Spi2RstW::new(self, 6)
    }
    #[doc = "Bit 7 - reg_ext0_rst"]
    #[inline(always)]
    pub fn i2c_ext0_rst(&mut self) -> I2cExt0RstW<'_, PeripRstEn0Spec> {
        I2cExt0RstW::new(self, 7)
    }
    #[doc = "Bit 8 - reg_uhci0_rst"]
    #[inline(always)]
    pub fn uhci0_rst(&mut self) -> Uhci0RstW<'_, PeripRstEn0Spec> {
        Uhci0RstW::new(self, 8)
    }
    #[doc = "Bit 9 - reg_rmt_rst"]
    #[inline(always)]
    pub fn rmt_rst(&mut self) -> RmtRstW<'_, PeripRstEn0Spec> {
        RmtRstW::new(self, 9)
    }
    #[doc = "Bit 10 - reg_pcnt_rst"]
    #[inline(always)]
    pub fn pcnt_rst(&mut self) -> PcntRstW<'_, PeripRstEn0Spec> {
        PcntRstW::new(self, 10)
    }
    #[doc = "Bit 11 - reg_ledc_rst"]
    #[inline(always)]
    pub fn ledc_rst(&mut self) -> LedcRstW<'_, PeripRstEn0Spec> {
        LedcRstW::new(self, 11)
    }
    #[doc = "Bit 12 - reg_uhci1_rst"]
    #[inline(always)]
    pub fn uhci1_rst(&mut self) -> Uhci1RstW<'_, PeripRstEn0Spec> {
        Uhci1RstW::new(self, 12)
    }
    #[doc = "Bit 13 - reg_timergroup_rst"]
    #[inline(always)]
    pub fn timergroup_rst(&mut self) -> TimergroupRstW<'_, PeripRstEn0Spec> {
        TimergroupRstW::new(self, 13)
    }
    #[doc = "Bit 14 - reg_efuse_rst"]
    #[inline(always)]
    pub fn efuse_rst(&mut self) -> EfuseRstW<'_, PeripRstEn0Spec> {
        EfuseRstW::new(self, 14)
    }
    #[doc = "Bit 15 - reg_timergroup1_rst"]
    #[inline(always)]
    pub fn timergroup1_rst(&mut self) -> Timergroup1RstW<'_, PeripRstEn0Spec> {
        Timergroup1RstW::new(self, 15)
    }
    #[doc = "Bit 16 - reg_spi3_rst"]
    #[inline(always)]
    pub fn spi3_rst(&mut self) -> Spi3RstW<'_, PeripRstEn0Spec> {
        Spi3RstW::new(self, 16)
    }
    #[doc = "Bit 17 - reg_pwm0_rst"]
    #[inline(always)]
    pub fn pwm0_rst(&mut self) -> Pwm0RstW<'_, PeripRstEn0Spec> {
        Pwm0RstW::new(self, 17)
    }
    #[doc = "Bit 18 - reg_ext1_rst"]
    #[inline(always)]
    pub fn ext1_rst(&mut self) -> Ext1RstW<'_, PeripRstEn0Spec> {
        Ext1RstW::new(self, 18)
    }
    #[doc = "Bit 19 - reg_can_rst"]
    #[inline(always)]
    pub fn twai_rst(&mut self) -> TwaiRstW<'_, PeripRstEn0Spec> {
        TwaiRstW::new(self, 19)
    }
    #[doc = "Bit 20 - reg_pwm1_rst"]
    #[inline(always)]
    pub fn pwm1_rst(&mut self) -> Pwm1RstW<'_, PeripRstEn0Spec> {
        Pwm1RstW::new(self, 20)
    }
    #[doc = "Bit 21 - reg_i2s1_rst"]
    #[inline(always)]
    pub fn i2s1_rst(&mut self) -> I2s1RstW<'_, PeripRstEn0Spec> {
        I2s1RstW::new(self, 21)
    }
    #[doc = "Bit 22 - reg_spi2_dma_rst"]
    #[inline(always)]
    pub fn spi2_dma_rst(&mut self) -> Spi2DmaRstW<'_, PeripRstEn0Spec> {
        Spi2DmaRstW::new(self, 22)
    }
    #[doc = "Bit 23 - reg_usb_device_rst"]
    #[inline(always)]
    pub fn usb_device_rst(&mut self) -> UsbDeviceRstW<'_, PeripRstEn0Spec> {
        UsbDeviceRstW::new(self, 23)
    }
    #[doc = "Bit 24 - reg_uart_mem_rst"]
    #[inline(always)]
    pub fn uart_mem_rst(&mut self) -> UartMemRstW<'_, PeripRstEn0Spec> {
        UartMemRstW::new(self, 24)
    }
    #[doc = "Bit 25 - reg_pwm2_rst"]
    #[inline(always)]
    pub fn pwm2_rst(&mut self) -> Pwm2RstW<'_, PeripRstEn0Spec> {
        Pwm2RstW::new(self, 25)
    }
    #[doc = "Bit 26 - reg_pwm3_rst"]
    #[inline(always)]
    pub fn pwm3_rst(&mut self) -> Pwm3RstW<'_, PeripRstEn0Spec> {
        Pwm3RstW::new(self, 26)
    }
    #[doc = "Bit 27 - reg_spi3_dma_rst"]
    #[inline(always)]
    pub fn spi3_dma_rst(&mut self) -> Spi3DmaRstW<'_, PeripRstEn0Spec> {
        Spi3DmaRstW::new(self, 27)
    }
    #[doc = "Bit 28 - reg_apb_saradc_rst"]
    #[inline(always)]
    pub fn apb_saradc_rst(&mut self) -> ApbSaradcRstW<'_, PeripRstEn0Spec> {
        ApbSaradcRstW::new(self, 28)
    }
    #[doc = "Bit 29 - reg_systimer_rst"]
    #[inline(always)]
    pub fn systimer_rst(&mut self) -> SystimerRstW<'_, PeripRstEn0Spec> {
        SystimerRstW::new(self, 29)
    }
    #[doc = "Bit 30 - reg_adc2_arb_rst"]
    #[inline(always)]
    pub fn adc2_arb_rst(&mut self) -> Adc2ArbRstW<'_, PeripRstEn0Spec> {
        Adc2ArbRstW::new(self, 30)
    }
    #[doc = "Bit 31 - reg_spi4_rst"]
    #[inline(always)]
    pub fn spi4_rst(&mut self) -> Spi4RstW<'_, PeripRstEn0Spec> {
        Spi4RstW::new(self, 31)
    }
}
#[doc = "reserved\n\nYou can [`read`](crate::Reg::read) this register and get [`perip_rst_en0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`perip_rst_en0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PeripRstEn0Spec;
impl crate::RegisterSpec for PeripRstEn0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`perip_rst_en0::R`](R) reader structure"]
impl crate::Readable for PeripRstEn0Spec {}
#[doc = "`write(|w| ..)` method takes [`perip_rst_en0::W`](W) writer structure"]
impl crate::Writable for PeripRstEn0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets PERIP_RST_EN0 to value 0"]
impl crate::Resettable for PeripRstEn0Spec {}
