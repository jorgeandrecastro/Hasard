#[doc = "Register `int_status` reader"]
pub type R = crate::R<IntStatusSpec>;
#[doc = "Register `int_status` writer"]
pub type W = crate::W<IntStatusSpec>;
#[doc = "Field `irq_uart1_status_bit` reader - "]
pub type IrqUart1StatusBitR = crate::BitReader;
#[doc = "Field `irq_uart1_status_bit` writer - "]
pub type IrqUart1StatusBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `irq_uart2_status_bit` reader - "]
pub type IrqUart2StatusBitR = crate::BitReader;
#[doc = "Field `irq_uart2_status_bit` writer - "]
pub type IrqUart2StatusBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `irq_i2c1_status_bit` reader - "]
pub type IrqI2c1StatusBitR = crate::BitReader;
#[doc = "Field `irq_i2c1_status_bit` writer - "]
pub type IrqI2c1StatusBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `irq_irda_status_bit` reader - "]
pub type IrqIrdaStatusBitR = crate::BitReader;
#[doc = "Field `irq_irda_status_bit` writer - "]
pub type IrqIrdaStatusBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `irq_i2s_pcm_status_bit` reader - "]
pub type IrqI2sPcmStatusBitR = crate::BitReader;
#[doc = "Field `irq_i2s_pcm_status_bit` writer - "]
pub type IrqI2sPcmStatusBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `irq_i2c2_status_bit` reader - "]
pub type IrqI2c2StatusBitR = crate::BitReader;
#[doc = "Field `irq_i2c2_status_bit` writer - "]
pub type IrqI2c2StatusBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `irq_spi_status_bit` reader - "]
pub type IrqSpiStatusBitR = crate::BitReader;
#[doc = "Field `irq_spi_status_bit` writer - "]
pub type IrqSpiStatusBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `irq_gpio_status_bit` reader - "]
pub type IrqGpioStatusBitR = crate::BitReader;
#[doc = "Field `irq_gpio_status_bit` writer - "]
pub type IrqGpioStatusBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `irq_tl410_watchdog_status_bit` reader - "]
pub type IrqTl410WatchdogStatusBitR = crate::BitReader;
#[doc = "Field `irq_tl410_watchdog_status_bit` writer - "]
pub type IrqTl410WatchdogStatusBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `irq_pwm_status_bit` reader - "]
pub type IrqPwmStatusBitR = crate::BitReader;
#[doc = "Field `irq_pwm_status_bit` writer - "]
pub type IrqPwmStatusBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `irq_audio_status_bit` reader - "]
pub type IrqAudioStatusBitR = crate::BitReader;
#[doc = "Field `irq_audio_status_bit` writer - "]
pub type IrqAudioStatusBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `irq_saradc_status_bit` reader - "]
pub type IrqSaradcStatusBitR = crate::BitReader;
#[doc = "Field `irq_saradc_status_bit` writer - "]
pub type IrqSaradcStatusBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `irq_sdio_status_bit` reader - "]
pub type IrqSdioStatusBitR = crate::BitReader;
#[doc = "Field `irq_sdio_status_bit` writer - "]
pub type IrqSdioStatusBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `irq_usb_status_bit` reader - "]
pub type IrqUsbStatusBitR = crate::BitReader;
#[doc = "Field `irq_usb_status_bit` writer - "]
pub type IrqUsbStatusBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `irq_fft_status_bit` reader - "]
pub type IrqFftStatusBitR = crate::BitReader;
#[doc = "Field `irq_fft_status_bit` writer - "]
pub type IrqFftStatusBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `irq_reserved_status_bit` reader - "]
pub type IrqReservedStatusBitR = crate::BitReader;
#[doc = "Field `irq_reserved_status_bit` writer - "]
pub type IrqReservedStatusBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `fiq_modem_status_bit` reader - "]
pub type FiqModemStatusBitR = crate::BitReader;
#[doc = "Field `fiq_modem_status_bit` writer - "]
pub type FiqModemStatusBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `fiq_mac_tx_rx_timer_status_bit` reader - "]
pub type FiqMacTxRxTimerStatusBitR = crate::BitReader;
#[doc = "Field `fiq_mac_tx_rx_timer_status_bit` writer - "]
pub type FiqMacTxRxTimerStatusBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `fiq_mac_tx_rx_misc_status_bit` reader - "]
pub type FiqMacTxRxMiscStatusBitR = crate::BitReader;
#[doc = "Field `fiq_mac_tx_rx_misc_status_bit` writer - "]
pub type FiqMacTxRxMiscStatusBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `fiq_mac_rx_trigger_status_bit` reader - "]
pub type FiqMacRxTriggerStatusBitR = crate::BitReader;
#[doc = "Field `fiq_mac_rx_trigger_status_bit` writer - "]
pub type FiqMacRxTriggerStatusBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `fiq_mac_tx_trigger_status_bit` reader - "]
pub type FiqMacTxTriggerStatusBitR = crate::BitReader;
#[doc = "Field `fiq_mac_tx_trigger_status_bit` writer - "]
pub type FiqMacTxTriggerStatusBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `fiq_mac_prot_trigger_status_bit` reader - "]
pub type FiqMacProtTriggerStatusBitR = crate::BitReader;
#[doc = "Field `fiq_mac_prot_trigger_status_bit` writer - "]
pub type FiqMacProtTriggerStatusBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `fiq_mac_general_status_bit` reader - "]
pub type FiqMacGeneralStatusBitR = crate::BitReader;
#[doc = "Field `fiq_mac_general_status_bit` writer - "]
pub type FiqMacGeneralStatusBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `fiq_sdio_dma_status_bit` reader - "]
pub type FiqSdioDmaStatusBitR = crate::BitReader;
#[doc = "Field `fiq_sdio_dma_status_bit` writer - "]
pub type FiqSdioDmaStatusBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `fiq_usb_plug_inout_status_bit` reader - "]
pub type FiqUsbPlugInoutStatusBitR = crate::BitReader;
#[doc = "Field `fiq_usb_plug_inout_status_bit` writer - "]
pub type FiqUsbPlugInoutStatusBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `fiq_security_status_bit` reader - "]
pub type FiqSecurityStatusBitR = crate::BitReader;
#[doc = "Field `fiq_security_status_bit` writer - "]
pub type FiqSecurityStatusBitW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn irq_uart1_status_bit(&self) -> IrqUart1StatusBitR {
        IrqUart1StatusBitR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn irq_uart2_status_bit(&self) -> IrqUart2StatusBitR {
        IrqUart2StatusBitR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn irq_i2c1_status_bit(&self) -> IrqI2c1StatusBitR {
        IrqI2c1StatusBitR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn irq_irda_status_bit(&self) -> IrqIrdaStatusBitR {
        IrqIrdaStatusBitR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn irq_i2s_pcm_status_bit(&self) -> IrqI2sPcmStatusBitR {
        IrqI2sPcmStatusBitR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn irq_i2c2_status_bit(&self) -> IrqI2c2StatusBitR {
        IrqI2c2StatusBitR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn irq_spi_status_bit(&self) -> IrqSpiStatusBitR {
        IrqSpiStatusBitR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn irq_gpio_status_bit(&self) -> IrqGpioStatusBitR {
        IrqGpioStatusBitR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn irq_tl410_watchdog_status_bit(&self) -> IrqTl410WatchdogStatusBitR {
        IrqTl410WatchdogStatusBitR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn irq_pwm_status_bit(&self) -> IrqPwmStatusBitR {
        IrqPwmStatusBitR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn irq_audio_status_bit(&self) -> IrqAudioStatusBitR {
        IrqAudioStatusBitR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn irq_saradc_status_bit(&self) -> IrqSaradcStatusBitR {
        IrqSaradcStatusBitR::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn irq_sdio_status_bit(&self) -> IrqSdioStatusBitR {
        IrqSdioStatusBitR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn irq_usb_status_bit(&self) -> IrqUsbStatusBitR {
        IrqUsbStatusBitR::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14"]
    #[inline(always)]
    pub fn irq_fft_status_bit(&self) -> IrqFftStatusBitR {
        IrqFftStatusBitR::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn irq_reserved_status_bit(&self) -> IrqReservedStatusBitR {
        IrqReservedStatusBitR::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn fiq_modem_status_bit(&self) -> FiqModemStatusBitR {
        FiqModemStatusBitR::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn fiq_mac_tx_rx_timer_status_bit(&self) -> FiqMacTxRxTimerStatusBitR {
        FiqMacTxRxTimerStatusBitR::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18"]
    #[inline(always)]
    pub fn fiq_mac_tx_rx_misc_status_bit(&self) -> FiqMacTxRxMiscStatusBitR {
        FiqMacTxRxMiscStatusBitR::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19"]
    #[inline(always)]
    pub fn fiq_mac_rx_trigger_status_bit(&self) -> FiqMacRxTriggerStatusBitR {
        FiqMacRxTriggerStatusBitR::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn fiq_mac_tx_trigger_status_bit(&self) -> FiqMacTxTriggerStatusBitR {
        FiqMacTxTriggerStatusBitR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn fiq_mac_prot_trigger_status_bit(&self) -> FiqMacProtTriggerStatusBitR {
        FiqMacProtTriggerStatusBitR::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn fiq_mac_general_status_bit(&self) -> FiqMacGeneralStatusBitR {
        FiqMacGeneralStatusBitR::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23"]
    #[inline(always)]
    pub fn fiq_sdio_dma_status_bit(&self) -> FiqSdioDmaStatusBitR {
        FiqSdioDmaStatusBitR::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn fiq_usb_plug_inout_status_bit(&self) -> FiqUsbPlugInoutStatusBitR {
        FiqUsbPlugInoutStatusBitR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn fiq_security_status_bit(&self) -> FiqSecurityStatusBitR {
        FiqSecurityStatusBitR::new(((self.bits >> 25) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn irq_uart1_status_bit(&mut self) -> IrqUart1StatusBitW<'_, IntStatusSpec> {
        IrqUart1StatusBitW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn irq_uart2_status_bit(&mut self) -> IrqUart2StatusBitW<'_, IntStatusSpec> {
        IrqUart2StatusBitW::new(self, 1)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn irq_i2c1_status_bit(&mut self) -> IrqI2c1StatusBitW<'_, IntStatusSpec> {
        IrqI2c1StatusBitW::new(self, 2)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn irq_irda_status_bit(&mut self) -> IrqIrdaStatusBitW<'_, IntStatusSpec> {
        IrqIrdaStatusBitW::new(self, 3)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn irq_i2s_pcm_status_bit(&mut self) -> IrqI2sPcmStatusBitW<'_, IntStatusSpec> {
        IrqI2sPcmStatusBitW::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn irq_i2c2_status_bit(&mut self) -> IrqI2c2StatusBitW<'_, IntStatusSpec> {
        IrqI2c2StatusBitW::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn irq_spi_status_bit(&mut self) -> IrqSpiStatusBitW<'_, IntStatusSpec> {
        IrqSpiStatusBitW::new(self, 6)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn irq_gpio_status_bit(&mut self) -> IrqGpioStatusBitW<'_, IntStatusSpec> {
        IrqGpioStatusBitW::new(self, 7)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn irq_tl410_watchdog_status_bit(&mut self) -> IrqTl410WatchdogStatusBitW<'_, IntStatusSpec> {
        IrqTl410WatchdogStatusBitW::new(self, 8)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn irq_pwm_status_bit(&mut self) -> IrqPwmStatusBitW<'_, IntStatusSpec> {
        IrqPwmStatusBitW::new(self, 9)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn irq_audio_status_bit(&mut self) -> IrqAudioStatusBitW<'_, IntStatusSpec> {
        IrqAudioStatusBitW::new(self, 10)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn irq_saradc_status_bit(&mut self) -> IrqSaradcStatusBitW<'_, IntStatusSpec> {
        IrqSaradcStatusBitW::new(self, 11)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn irq_sdio_status_bit(&mut self) -> IrqSdioStatusBitW<'_, IntStatusSpec> {
        IrqSdioStatusBitW::new(self, 12)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn irq_usb_status_bit(&mut self) -> IrqUsbStatusBitW<'_, IntStatusSpec> {
        IrqUsbStatusBitW::new(self, 13)
    }
    #[doc = "Bit 14"]
    #[inline(always)]
    pub fn irq_fft_status_bit(&mut self) -> IrqFftStatusBitW<'_, IntStatusSpec> {
        IrqFftStatusBitW::new(self, 14)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn irq_reserved_status_bit(&mut self) -> IrqReservedStatusBitW<'_, IntStatusSpec> {
        IrqReservedStatusBitW::new(self, 15)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn fiq_modem_status_bit(&mut self) -> FiqModemStatusBitW<'_, IntStatusSpec> {
        FiqModemStatusBitW::new(self, 16)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn fiq_mac_tx_rx_timer_status_bit(&mut self) -> FiqMacTxRxTimerStatusBitW<'_, IntStatusSpec> {
        FiqMacTxRxTimerStatusBitW::new(self, 17)
    }
    #[doc = "Bit 18"]
    #[inline(always)]
    pub fn fiq_mac_tx_rx_misc_status_bit(&mut self) -> FiqMacTxRxMiscStatusBitW<'_, IntStatusSpec> {
        FiqMacTxRxMiscStatusBitW::new(self, 18)
    }
    #[doc = "Bit 19"]
    #[inline(always)]
    pub fn fiq_mac_rx_trigger_status_bit(&mut self) -> FiqMacRxTriggerStatusBitW<'_, IntStatusSpec> {
        FiqMacRxTriggerStatusBitW::new(self, 19)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn fiq_mac_tx_trigger_status_bit(&mut self) -> FiqMacTxTriggerStatusBitW<'_, IntStatusSpec> {
        FiqMacTxTriggerStatusBitW::new(self, 20)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn fiq_mac_prot_trigger_status_bit(&mut self) -> FiqMacProtTriggerStatusBitW<'_, IntStatusSpec> {
        FiqMacProtTriggerStatusBitW::new(self, 21)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn fiq_mac_general_status_bit(&mut self) -> FiqMacGeneralStatusBitW<'_, IntStatusSpec> {
        FiqMacGeneralStatusBitW::new(self, 22)
    }
    #[doc = "Bit 23"]
    #[inline(always)]
    pub fn fiq_sdio_dma_status_bit(&mut self) -> FiqSdioDmaStatusBitW<'_, IntStatusSpec> {
        FiqSdioDmaStatusBitW::new(self, 23)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn fiq_usb_plug_inout_status_bit(&mut self) -> FiqUsbPlugInoutStatusBitW<'_, IntStatusSpec> {
        FiqUsbPlugInoutStatusBitW::new(self, 24)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn fiq_security_status_bit(&mut self) -> FiqSecurityStatusBitW<'_, IntStatusSpec> {
        FiqSecurityStatusBitW::new(self, 25)
    }
}
#[doc = "int_status register\n\nYou can [`read`](crate::Reg::read) this register and get [`int_status::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`int_status::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IntStatusSpec;
impl crate::RegisterSpec for IntStatusSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`int_status::R`](R) reader structure"]
impl crate::Readable for IntStatusSpec {}
#[doc = "`write(|w| ..)` method takes [`int_status::W`](W) writer structure"]
impl crate::Writable for IntStatusSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets int_status to value 0"]
impl crate::Resettable for IntStatusSpec {}
