#[doc = "Register `PERIP_CLK_EN0` reader"]
pub type R = crate::R<PeripClkEn0Spec>;
#[doc = "Register `PERIP_CLK_EN0` writer"]
pub type W = crate::W<PeripClkEn0Spec>;
#[doc = "Field `TIMERS_CLK_EN` reader - reg_timers_clk_en"]
pub type TimersClkEnR = crate::BitReader;
#[doc = "Field `TIMERS_CLK_EN` writer - reg_timers_clk_en"]
pub type TimersClkEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SPI01_CLK_EN` reader - reg_spi01_clk_en"]
pub type Spi01ClkEnR = crate::BitReader;
#[doc = "Field `SPI01_CLK_EN` writer - reg_spi01_clk_en"]
pub type Spi01ClkEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `UART_CLK_EN` reader - reg_uart_clk_en"]
pub type UartClkEnR = crate::BitReader;
#[doc = "Field `UART_CLK_EN` writer - reg_uart_clk_en"]
pub type UartClkEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `WDG_CLK_EN` reader - reg_wdg_clk_en"]
pub type WdgClkEnR = crate::BitReader;
#[doc = "Field `WDG_CLK_EN` writer - reg_wdg_clk_en"]
pub type WdgClkEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `I2S0_CLK_EN` reader - reg_i2s0_clk_en"]
pub type I2s0ClkEnR = crate::BitReader;
#[doc = "Field `I2S0_CLK_EN` writer - reg_i2s0_clk_en"]
pub type I2s0ClkEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `UART1_CLK_EN` reader - reg_uart1_clk_en"]
pub type Uart1ClkEnR = crate::BitReader;
#[doc = "Field `UART1_CLK_EN` writer - reg_uart1_clk_en"]
pub type Uart1ClkEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SPI2_CLK_EN` reader - reg_spi2_clk_en"]
pub type Spi2ClkEnR = crate::BitReader;
#[doc = "Field `SPI2_CLK_EN` writer - reg_spi2_clk_en"]
pub type Spi2ClkEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `I2C_EXT0_CLK_EN` reader - reg_ext0_clk_en"]
pub type I2cExt0ClkEnR = crate::BitReader;
#[doc = "Field `I2C_EXT0_CLK_EN` writer - reg_ext0_clk_en"]
pub type I2cExt0ClkEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `UHCI0_CLK_EN` reader - reg_uhci0_clk_en"]
pub type Uhci0ClkEnR = crate::BitReader;
#[doc = "Field `UHCI0_CLK_EN` writer - reg_uhci0_clk_en"]
pub type Uhci0ClkEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RMT_CLK_EN` reader - reg_rmt_clk_en"]
pub type RmtClkEnR = crate::BitReader;
#[doc = "Field `RMT_CLK_EN` writer - reg_rmt_clk_en"]
pub type RmtClkEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PCNT_CLK_EN` reader - reg_pcnt_clk_en"]
pub type PcntClkEnR = crate::BitReader;
#[doc = "Field `PCNT_CLK_EN` writer - reg_pcnt_clk_en"]
pub type PcntClkEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `LEDC_CLK_EN` reader - reg_ledc_clk_en"]
pub type LedcClkEnR = crate::BitReader;
#[doc = "Field `LEDC_CLK_EN` writer - reg_ledc_clk_en"]
pub type LedcClkEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `UHCI1_CLK_EN` reader - reg_uhci1_clk_en"]
pub type Uhci1ClkEnR = crate::BitReader;
#[doc = "Field `UHCI1_CLK_EN` writer - reg_uhci1_clk_en"]
pub type Uhci1ClkEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `TIMERGROUP_CLK_EN` reader - reg_timergroup_clk_en"]
pub type TimergroupClkEnR = crate::BitReader;
#[doc = "Field `TIMERGROUP_CLK_EN` writer - reg_timergroup_clk_en"]
pub type TimergroupClkEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `EFUSE_CLK_EN` reader - reg_efuse_clk_en"]
pub type EfuseClkEnR = crate::BitReader;
#[doc = "Field `EFUSE_CLK_EN` writer - reg_efuse_clk_en"]
pub type EfuseClkEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `TIMERGROUP1_CLK_EN` reader - reg_timergroup1_clk_en"]
pub type Timergroup1ClkEnR = crate::BitReader;
#[doc = "Field `TIMERGROUP1_CLK_EN` writer - reg_timergroup1_clk_en"]
pub type Timergroup1ClkEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SPI3_CLK_EN` reader - reg_spi3_clk_en"]
pub type Spi3ClkEnR = crate::BitReader;
#[doc = "Field `SPI3_CLK_EN` writer - reg_spi3_clk_en"]
pub type Spi3ClkEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PWM0_CLK_EN` reader - reg_pwm0_clk_en"]
pub type Pwm0ClkEnR = crate::BitReader;
#[doc = "Field `PWM0_CLK_EN` writer - reg_pwm0_clk_en"]
pub type Pwm0ClkEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `EXT1_CLK_EN` reader - reg_ext1_clk_en"]
pub type Ext1ClkEnR = crate::BitReader;
#[doc = "Field `EXT1_CLK_EN` writer - reg_ext1_clk_en"]
pub type Ext1ClkEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `TWAI_CLK_EN` reader - reg_can_clk_en"]
pub type TwaiClkEnR = crate::BitReader;
#[doc = "Field `TWAI_CLK_EN` writer - reg_can_clk_en"]
pub type TwaiClkEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PWM1_CLK_EN` reader - reg_pwm1_clk_en"]
pub type Pwm1ClkEnR = crate::BitReader;
#[doc = "Field `PWM1_CLK_EN` writer - reg_pwm1_clk_en"]
pub type Pwm1ClkEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `I2S1_CLK_EN` reader - reg_i2s1_clk_en"]
pub type I2s1ClkEnR = crate::BitReader;
#[doc = "Field `I2S1_CLK_EN` writer - reg_i2s1_clk_en"]
pub type I2s1ClkEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SPI2_DMA_CLK_EN` reader - reg_spi2_dma_clk_en"]
pub type Spi2DmaClkEnR = crate::BitReader;
#[doc = "Field `SPI2_DMA_CLK_EN` writer - reg_spi2_dma_clk_en"]
pub type Spi2DmaClkEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `USB_DEVICE_CLK_EN` reader - reg_usb_device_clk_en"]
pub type UsbDeviceClkEnR = crate::BitReader;
#[doc = "Field `USB_DEVICE_CLK_EN` writer - reg_usb_device_clk_en"]
pub type UsbDeviceClkEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `UART_MEM_CLK_EN` reader - reg_uart_mem_clk_en"]
pub type UartMemClkEnR = crate::BitReader;
#[doc = "Field `UART_MEM_CLK_EN` writer - reg_uart_mem_clk_en"]
pub type UartMemClkEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PWM2_CLK_EN` reader - reg_pwm2_clk_en"]
pub type Pwm2ClkEnR = crate::BitReader;
#[doc = "Field `PWM2_CLK_EN` writer - reg_pwm2_clk_en"]
pub type Pwm2ClkEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PWM3_CLK_EN` reader - reg_pwm3_clk_en"]
pub type Pwm3ClkEnR = crate::BitReader;
#[doc = "Field `PWM3_CLK_EN` writer - reg_pwm3_clk_en"]
pub type Pwm3ClkEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SPI3_DMA_CLK_EN` reader - reg_spi3_dma_clk_en"]
pub type Spi3DmaClkEnR = crate::BitReader;
#[doc = "Field `SPI3_DMA_CLK_EN` writer - reg_spi3_dma_clk_en"]
pub type Spi3DmaClkEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `APB_SARADC_CLK_EN` reader - reg_apb_saradc_clk_en"]
pub type ApbSaradcClkEnR = crate::BitReader;
#[doc = "Field `APB_SARADC_CLK_EN` writer - reg_apb_saradc_clk_en"]
pub type ApbSaradcClkEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SYSTIMER_CLK_EN` reader - reg_systimer_clk_en"]
pub type SystimerClkEnR = crate::BitReader;
#[doc = "Field `SYSTIMER_CLK_EN` writer - reg_systimer_clk_en"]
pub type SystimerClkEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ADC2_ARB_CLK_EN` reader - reg_adc2_arb_clk_en"]
pub type Adc2ArbClkEnR = crate::BitReader;
#[doc = "Field `ADC2_ARB_CLK_EN` writer - reg_adc2_arb_clk_en"]
pub type Adc2ArbClkEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SPI4_CLK_EN` reader - reg_spi4_clk_en"]
pub type Spi4ClkEnR = crate::BitReader;
#[doc = "Field `SPI4_CLK_EN` writer - reg_spi4_clk_en"]
pub type Spi4ClkEnW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - reg_timers_clk_en"]
    #[inline(always)]
    pub fn timers_clk_en(&self) -> TimersClkEnR {
        TimersClkEnR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - reg_spi01_clk_en"]
    #[inline(always)]
    pub fn spi01_clk_en(&self) -> Spi01ClkEnR {
        Spi01ClkEnR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - reg_uart_clk_en"]
    #[inline(always)]
    pub fn uart_clk_en(&self) -> UartClkEnR {
        UartClkEnR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - reg_wdg_clk_en"]
    #[inline(always)]
    pub fn wdg_clk_en(&self) -> WdgClkEnR {
        WdgClkEnR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - reg_i2s0_clk_en"]
    #[inline(always)]
    pub fn i2s0_clk_en(&self) -> I2s0ClkEnR {
        I2s0ClkEnR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - reg_uart1_clk_en"]
    #[inline(always)]
    pub fn uart1_clk_en(&self) -> Uart1ClkEnR {
        Uart1ClkEnR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - reg_spi2_clk_en"]
    #[inline(always)]
    pub fn spi2_clk_en(&self) -> Spi2ClkEnR {
        Spi2ClkEnR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - reg_ext0_clk_en"]
    #[inline(always)]
    pub fn i2c_ext0_clk_en(&self) -> I2cExt0ClkEnR {
        I2cExt0ClkEnR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - reg_uhci0_clk_en"]
    #[inline(always)]
    pub fn uhci0_clk_en(&self) -> Uhci0ClkEnR {
        Uhci0ClkEnR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - reg_rmt_clk_en"]
    #[inline(always)]
    pub fn rmt_clk_en(&self) -> RmtClkEnR {
        RmtClkEnR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - reg_pcnt_clk_en"]
    #[inline(always)]
    pub fn pcnt_clk_en(&self) -> PcntClkEnR {
        PcntClkEnR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - reg_ledc_clk_en"]
    #[inline(always)]
    pub fn ledc_clk_en(&self) -> LedcClkEnR {
        LedcClkEnR::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - reg_uhci1_clk_en"]
    #[inline(always)]
    pub fn uhci1_clk_en(&self) -> Uhci1ClkEnR {
        Uhci1ClkEnR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - reg_timergroup_clk_en"]
    #[inline(always)]
    pub fn timergroup_clk_en(&self) -> TimergroupClkEnR {
        TimergroupClkEnR::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - reg_efuse_clk_en"]
    #[inline(always)]
    pub fn efuse_clk_en(&self) -> EfuseClkEnR {
        EfuseClkEnR::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - reg_timergroup1_clk_en"]
    #[inline(always)]
    pub fn timergroup1_clk_en(&self) -> Timergroup1ClkEnR {
        Timergroup1ClkEnR::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - reg_spi3_clk_en"]
    #[inline(always)]
    pub fn spi3_clk_en(&self) -> Spi3ClkEnR {
        Spi3ClkEnR::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - reg_pwm0_clk_en"]
    #[inline(always)]
    pub fn pwm0_clk_en(&self) -> Pwm0ClkEnR {
        Pwm0ClkEnR::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - reg_ext1_clk_en"]
    #[inline(always)]
    pub fn ext1_clk_en(&self) -> Ext1ClkEnR {
        Ext1ClkEnR::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - reg_can_clk_en"]
    #[inline(always)]
    pub fn twai_clk_en(&self) -> TwaiClkEnR {
        TwaiClkEnR::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - reg_pwm1_clk_en"]
    #[inline(always)]
    pub fn pwm1_clk_en(&self) -> Pwm1ClkEnR {
        Pwm1ClkEnR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - reg_i2s1_clk_en"]
    #[inline(always)]
    pub fn i2s1_clk_en(&self) -> I2s1ClkEnR {
        I2s1ClkEnR::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - reg_spi2_dma_clk_en"]
    #[inline(always)]
    pub fn spi2_dma_clk_en(&self) -> Spi2DmaClkEnR {
        Spi2DmaClkEnR::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - reg_usb_device_clk_en"]
    #[inline(always)]
    pub fn usb_device_clk_en(&self) -> UsbDeviceClkEnR {
        UsbDeviceClkEnR::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - reg_uart_mem_clk_en"]
    #[inline(always)]
    pub fn uart_mem_clk_en(&self) -> UartMemClkEnR {
        UartMemClkEnR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - reg_pwm2_clk_en"]
    #[inline(always)]
    pub fn pwm2_clk_en(&self) -> Pwm2ClkEnR {
        Pwm2ClkEnR::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - reg_pwm3_clk_en"]
    #[inline(always)]
    pub fn pwm3_clk_en(&self) -> Pwm3ClkEnR {
        Pwm3ClkEnR::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - reg_spi3_dma_clk_en"]
    #[inline(always)]
    pub fn spi3_dma_clk_en(&self) -> Spi3DmaClkEnR {
        Spi3DmaClkEnR::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - reg_apb_saradc_clk_en"]
    #[inline(always)]
    pub fn apb_saradc_clk_en(&self) -> ApbSaradcClkEnR {
        ApbSaradcClkEnR::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - reg_systimer_clk_en"]
    #[inline(always)]
    pub fn systimer_clk_en(&self) -> SystimerClkEnR {
        SystimerClkEnR::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - reg_adc2_arb_clk_en"]
    #[inline(always)]
    pub fn adc2_arb_clk_en(&self) -> Adc2ArbClkEnR {
        Adc2ArbClkEnR::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - reg_spi4_clk_en"]
    #[inline(always)]
    pub fn spi4_clk_en(&self) -> Spi4ClkEnR {
        Spi4ClkEnR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - reg_timers_clk_en"]
    #[inline(always)]
    pub fn timers_clk_en(&mut self) -> TimersClkEnW<'_, PeripClkEn0Spec> {
        TimersClkEnW::new(self, 0)
    }
    #[doc = "Bit 1 - reg_spi01_clk_en"]
    #[inline(always)]
    pub fn spi01_clk_en(&mut self) -> Spi01ClkEnW<'_, PeripClkEn0Spec> {
        Spi01ClkEnW::new(self, 1)
    }
    #[doc = "Bit 2 - reg_uart_clk_en"]
    #[inline(always)]
    pub fn uart_clk_en(&mut self) -> UartClkEnW<'_, PeripClkEn0Spec> {
        UartClkEnW::new(self, 2)
    }
    #[doc = "Bit 3 - reg_wdg_clk_en"]
    #[inline(always)]
    pub fn wdg_clk_en(&mut self) -> WdgClkEnW<'_, PeripClkEn0Spec> {
        WdgClkEnW::new(self, 3)
    }
    #[doc = "Bit 4 - reg_i2s0_clk_en"]
    #[inline(always)]
    pub fn i2s0_clk_en(&mut self) -> I2s0ClkEnW<'_, PeripClkEn0Spec> {
        I2s0ClkEnW::new(self, 4)
    }
    #[doc = "Bit 5 - reg_uart1_clk_en"]
    #[inline(always)]
    pub fn uart1_clk_en(&mut self) -> Uart1ClkEnW<'_, PeripClkEn0Spec> {
        Uart1ClkEnW::new(self, 5)
    }
    #[doc = "Bit 6 - reg_spi2_clk_en"]
    #[inline(always)]
    pub fn spi2_clk_en(&mut self) -> Spi2ClkEnW<'_, PeripClkEn0Spec> {
        Spi2ClkEnW::new(self, 6)
    }
    #[doc = "Bit 7 - reg_ext0_clk_en"]
    #[inline(always)]
    pub fn i2c_ext0_clk_en(&mut self) -> I2cExt0ClkEnW<'_, PeripClkEn0Spec> {
        I2cExt0ClkEnW::new(self, 7)
    }
    #[doc = "Bit 8 - reg_uhci0_clk_en"]
    #[inline(always)]
    pub fn uhci0_clk_en(&mut self) -> Uhci0ClkEnW<'_, PeripClkEn0Spec> {
        Uhci0ClkEnW::new(self, 8)
    }
    #[doc = "Bit 9 - reg_rmt_clk_en"]
    #[inline(always)]
    pub fn rmt_clk_en(&mut self) -> RmtClkEnW<'_, PeripClkEn0Spec> {
        RmtClkEnW::new(self, 9)
    }
    #[doc = "Bit 10 - reg_pcnt_clk_en"]
    #[inline(always)]
    pub fn pcnt_clk_en(&mut self) -> PcntClkEnW<'_, PeripClkEn0Spec> {
        PcntClkEnW::new(self, 10)
    }
    #[doc = "Bit 11 - reg_ledc_clk_en"]
    #[inline(always)]
    pub fn ledc_clk_en(&mut self) -> LedcClkEnW<'_, PeripClkEn0Spec> {
        LedcClkEnW::new(self, 11)
    }
    #[doc = "Bit 12 - reg_uhci1_clk_en"]
    #[inline(always)]
    pub fn uhci1_clk_en(&mut self) -> Uhci1ClkEnW<'_, PeripClkEn0Spec> {
        Uhci1ClkEnW::new(self, 12)
    }
    #[doc = "Bit 13 - reg_timergroup_clk_en"]
    #[inline(always)]
    pub fn timergroup_clk_en(&mut self) -> TimergroupClkEnW<'_, PeripClkEn0Spec> {
        TimergroupClkEnW::new(self, 13)
    }
    #[doc = "Bit 14 - reg_efuse_clk_en"]
    #[inline(always)]
    pub fn efuse_clk_en(&mut self) -> EfuseClkEnW<'_, PeripClkEn0Spec> {
        EfuseClkEnW::new(self, 14)
    }
    #[doc = "Bit 15 - reg_timergroup1_clk_en"]
    #[inline(always)]
    pub fn timergroup1_clk_en(&mut self) -> Timergroup1ClkEnW<'_, PeripClkEn0Spec> {
        Timergroup1ClkEnW::new(self, 15)
    }
    #[doc = "Bit 16 - reg_spi3_clk_en"]
    #[inline(always)]
    pub fn spi3_clk_en(&mut self) -> Spi3ClkEnW<'_, PeripClkEn0Spec> {
        Spi3ClkEnW::new(self, 16)
    }
    #[doc = "Bit 17 - reg_pwm0_clk_en"]
    #[inline(always)]
    pub fn pwm0_clk_en(&mut self) -> Pwm0ClkEnW<'_, PeripClkEn0Spec> {
        Pwm0ClkEnW::new(self, 17)
    }
    #[doc = "Bit 18 - reg_ext1_clk_en"]
    #[inline(always)]
    pub fn ext1_clk_en(&mut self) -> Ext1ClkEnW<'_, PeripClkEn0Spec> {
        Ext1ClkEnW::new(self, 18)
    }
    #[doc = "Bit 19 - reg_can_clk_en"]
    #[inline(always)]
    pub fn twai_clk_en(&mut self) -> TwaiClkEnW<'_, PeripClkEn0Spec> {
        TwaiClkEnW::new(self, 19)
    }
    #[doc = "Bit 20 - reg_pwm1_clk_en"]
    #[inline(always)]
    pub fn pwm1_clk_en(&mut self) -> Pwm1ClkEnW<'_, PeripClkEn0Spec> {
        Pwm1ClkEnW::new(self, 20)
    }
    #[doc = "Bit 21 - reg_i2s1_clk_en"]
    #[inline(always)]
    pub fn i2s1_clk_en(&mut self) -> I2s1ClkEnW<'_, PeripClkEn0Spec> {
        I2s1ClkEnW::new(self, 21)
    }
    #[doc = "Bit 22 - reg_spi2_dma_clk_en"]
    #[inline(always)]
    pub fn spi2_dma_clk_en(&mut self) -> Spi2DmaClkEnW<'_, PeripClkEn0Spec> {
        Spi2DmaClkEnW::new(self, 22)
    }
    #[doc = "Bit 23 - reg_usb_device_clk_en"]
    #[inline(always)]
    pub fn usb_device_clk_en(&mut self) -> UsbDeviceClkEnW<'_, PeripClkEn0Spec> {
        UsbDeviceClkEnW::new(self, 23)
    }
    #[doc = "Bit 24 - reg_uart_mem_clk_en"]
    #[inline(always)]
    pub fn uart_mem_clk_en(&mut self) -> UartMemClkEnW<'_, PeripClkEn0Spec> {
        UartMemClkEnW::new(self, 24)
    }
    #[doc = "Bit 25 - reg_pwm2_clk_en"]
    #[inline(always)]
    pub fn pwm2_clk_en(&mut self) -> Pwm2ClkEnW<'_, PeripClkEn0Spec> {
        Pwm2ClkEnW::new(self, 25)
    }
    #[doc = "Bit 26 - reg_pwm3_clk_en"]
    #[inline(always)]
    pub fn pwm3_clk_en(&mut self) -> Pwm3ClkEnW<'_, PeripClkEn0Spec> {
        Pwm3ClkEnW::new(self, 26)
    }
    #[doc = "Bit 27 - reg_spi3_dma_clk_en"]
    #[inline(always)]
    pub fn spi3_dma_clk_en(&mut self) -> Spi3DmaClkEnW<'_, PeripClkEn0Spec> {
        Spi3DmaClkEnW::new(self, 27)
    }
    #[doc = "Bit 28 - reg_apb_saradc_clk_en"]
    #[inline(always)]
    pub fn apb_saradc_clk_en(&mut self) -> ApbSaradcClkEnW<'_, PeripClkEn0Spec> {
        ApbSaradcClkEnW::new(self, 28)
    }
    #[doc = "Bit 29 - reg_systimer_clk_en"]
    #[inline(always)]
    pub fn systimer_clk_en(&mut self) -> SystimerClkEnW<'_, PeripClkEn0Spec> {
        SystimerClkEnW::new(self, 29)
    }
    #[doc = "Bit 30 - reg_adc2_arb_clk_en"]
    #[inline(always)]
    pub fn adc2_arb_clk_en(&mut self) -> Adc2ArbClkEnW<'_, PeripClkEn0Spec> {
        Adc2ArbClkEnW::new(self, 30)
    }
    #[doc = "Bit 31 - reg_spi4_clk_en"]
    #[inline(always)]
    pub fn spi4_clk_en(&mut self) -> Spi4ClkEnW<'_, PeripClkEn0Spec> {
        Spi4ClkEnW::new(self, 31)
    }
}
#[doc = "peripheral clock gating register\n\nYou can [`read`](crate::Reg::read) this register and get [`perip_clk_en0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`perip_clk_en0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PeripClkEn0Spec;
impl crate::RegisterSpec for PeripClkEn0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`perip_clk_en0::R`](R) reader structure"]
impl crate::Readable for PeripClkEn0Spec {}
#[doc = "`write(|w| ..)` method takes [`perip_clk_en0::W`](W) writer structure"]
impl crate::Writable for PeripClkEn0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets PERIP_CLK_EN0 to value 0xf9c1_e06f"]
impl crate::Resettable for PeripClkEn0Spec {
    const RESET_VALUE: u32 = 0xf9c1_e06f;
}
