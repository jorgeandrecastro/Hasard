#[doc = "Register `interrupt_enable` reader"]
pub type R = crate::R<InterruptEnableSpec>;
#[doc = "Register `interrupt_enable` writer"]
pub type W = crate::W<InterruptEnableSpec>;
#[doc = "Field `irq_uart1_en_bit` reader - "]
pub type IrqUart1EnBitR = crate::BitReader;
#[doc = "Field `irq_uart1_en_bit` writer - "]
pub type IrqUart1EnBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `irq_uart2_en_bit` reader - "]
pub type IrqUart2EnBitR = crate::BitReader;
#[doc = "Field `irq_uart2_en_bit` writer - "]
pub type IrqUart2EnBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `irq_i2c1_en_bit` reader - "]
pub type IrqI2c1EnBitR = crate::BitReader;
#[doc = "Field `irq_i2c1_en_bit` writer - "]
pub type IrqI2c1EnBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `irq_irda_en_bit` reader - "]
pub type IrqIrdaEnBitR = crate::BitReader;
#[doc = "Field `irq_irda_en_bit` writer - "]
pub type IrqIrdaEnBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `irq_i2c2_en_bit` reader - "]
pub type IrqI2c2EnBitR = crate::BitReader;
#[doc = "Field `irq_i2c2_en_bit` writer - "]
pub type IrqI2c2EnBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `irq_spi_en_bit` reader - "]
pub type IrqSpiEnBitR = crate::BitReader;
#[doc = "Field `irq_spi_en_bit` writer - "]
pub type IrqSpiEnBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `irq_gpio_en_bit` reader - "]
pub type IrqGpioEnBitR = crate::BitReader;
#[doc = "Field `irq_gpio_en_bit` writer - "]
pub type IrqGpioEnBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `irq_timer_en_bit` reader - "]
pub type IrqTimerEnBitR = crate::BitReader;
#[doc = "Field `irq_timer_en_bit` writer - "]
pub type IrqTimerEnBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `irq_pwm_en_bit` reader - "]
pub type IrqPwmEnBitR = crate::BitReader;
#[doc = "Field `irq_pwm_en_bit` writer - "]
pub type IrqPwmEnBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `irq_saradc_en_bit` reader - "]
pub type IrqSaradcEnBitR = crate::BitReader;
#[doc = "Field `irq_saradc_en_bit` writer - "]
pub type IrqSaradcEnBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `irq_sdio_en_bit` reader - "]
pub type IrqSdioEnBitR = crate::BitReader;
#[doc = "Field `irq_sdio_en_bit` writer - "]
pub type IrqSdioEnBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `irq_security_en_bit` reader - "]
pub type IrqSecurityEnBitR = crate::BitReader;
#[doc = "Field `irq_security_en_bit` writer - "]
pub type IrqSecurityEnBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `irq_la_en_bit` reader - "]
pub type IrqLaEnBitR = crate::BitReader;
#[doc = "Field `irq_la_en_bit` writer - "]
pub type IrqLaEnBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `irq_gdma_en_bit` reader - "]
pub type IrqGdmaEnBitR = crate::BitReader;
#[doc = "Field `irq_gdma_en_bit` writer - "]
pub type IrqGdmaEnBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `fiq_modem_en_bit` reader - "]
pub type FiqModemEnBitR = crate::BitReader;
#[doc = "Field `fiq_modem_en_bit` writer - "]
pub type FiqModemEnBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `fiq_mac_tx_rx_timer_en_bit` reader - "]
pub type FiqMacTxRxTimerEnBitR = crate::BitReader;
#[doc = "Field `fiq_mac_tx_rx_timer_en_bit` writer - "]
pub type FiqMacTxRxTimerEnBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `fiq_mac_tx_rx_misc_en_bit` reader - "]
pub type FiqMacTxRxMiscEnBitR = crate::BitReader;
#[doc = "Field `fiq_mac_tx_rx_misc_en_bit` writer - "]
pub type FiqMacTxRxMiscEnBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `fiq_mac_rx_trigger_en_bit` reader - "]
pub type FiqMacRxTriggerEnBitR = crate::BitReader;
#[doc = "Field `fiq_mac_rx_trigger_en_bit` writer - "]
pub type FiqMacRxTriggerEnBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `fiq_mac_tx_trigger_en_bit` reader - "]
pub type FiqMacTxTriggerEnBitR = crate::BitReader;
#[doc = "Field `fiq_mac_tx_trigger_en_bit` writer - "]
pub type FiqMacTxTriggerEnBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `fiq_mac_prot_trigger_en_bit` reader - "]
pub type FiqMacProtTriggerEnBitR = crate::BitReader;
#[doc = "Field `fiq_mac_prot_trigger_en_bit` writer - "]
pub type FiqMacProtTriggerEnBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `fiq_mac_general_en_bit` reader - "]
pub type FiqMacGeneralEnBitR = crate::BitReader;
#[doc = "Field `fiq_mac_general_en_bit` writer - "]
pub type FiqMacGeneralEnBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `fiq_mac_wakeup_en_bit` reader - "]
pub type FiqMacWakeupEnBitR = crate::BitReader;
#[doc = "Field `fiq_mac_wakeup_en_bit` writer - "]
pub type FiqMacWakeupEnBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `fiq_dpll_unlock_en_bit` reader - "]
pub type FiqDpllUnlockEnBitR = crate::BitReader;
#[doc = "Field `fiq_dpll_unlock_en_bit` writer - "]
pub type FiqDpllUnlockEnBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `fiq_btdm_en_bit` reader - "]
pub type FiqBtdmEnBitR = crate::BitReader;
#[doc = "Field `fiq_btdm_en_bit` writer - "]
pub type FiqBtdmEnBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `fiq_ble_en_bit` reader - "]
pub type FiqBleEnBitR = crate::BitReader;
#[doc = "Field `fiq_ble_en_bit` writer - "]
pub type FiqBleEnBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `fiq_bt_en_bit` reader - "]
pub type FiqBtEnBitR = crate::BitReader;
#[doc = "Field `fiq_bt_en_bit` writer - "]
pub type FiqBtEnBitW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn irq_uart1_en_bit(&self) -> IrqUart1EnBitR {
        IrqUart1EnBitR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn irq_uart2_en_bit(&self) -> IrqUart2EnBitR {
        IrqUart2EnBitR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn irq_i2c1_en_bit(&self) -> IrqI2c1EnBitR {
        IrqI2c1EnBitR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn irq_irda_en_bit(&self) -> IrqIrdaEnBitR {
        IrqIrdaEnBitR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn irq_i2c2_en_bit(&self) -> IrqI2c2EnBitR {
        IrqI2c2EnBitR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn irq_spi_en_bit(&self) -> IrqSpiEnBitR {
        IrqSpiEnBitR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn irq_gpio_en_bit(&self) -> IrqGpioEnBitR {
        IrqGpioEnBitR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn irq_timer_en_bit(&self) -> IrqTimerEnBitR {
        IrqTimerEnBitR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn irq_pwm_en_bit(&self) -> IrqPwmEnBitR {
        IrqPwmEnBitR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn irq_saradc_en_bit(&self) -> IrqSaradcEnBitR {
        IrqSaradcEnBitR::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn irq_sdio_en_bit(&self) -> IrqSdioEnBitR {
        IrqSdioEnBitR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn irq_security_en_bit(&self) -> IrqSecurityEnBitR {
        IrqSecurityEnBitR::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14"]
    #[inline(always)]
    pub fn irq_la_en_bit(&self) -> IrqLaEnBitR {
        IrqLaEnBitR::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn irq_gdma_en_bit(&self) -> IrqGdmaEnBitR {
        IrqGdmaEnBitR::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn fiq_modem_en_bit(&self) -> FiqModemEnBitR {
        FiqModemEnBitR::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn fiq_mac_tx_rx_timer_en_bit(&self) -> FiqMacTxRxTimerEnBitR {
        FiqMacTxRxTimerEnBitR::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18"]
    #[inline(always)]
    pub fn fiq_mac_tx_rx_misc_en_bit(&self) -> FiqMacTxRxMiscEnBitR {
        FiqMacTxRxMiscEnBitR::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19"]
    #[inline(always)]
    pub fn fiq_mac_rx_trigger_en_bit(&self) -> FiqMacRxTriggerEnBitR {
        FiqMacRxTriggerEnBitR::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn fiq_mac_tx_trigger_en_bit(&self) -> FiqMacTxTriggerEnBitR {
        FiqMacTxTriggerEnBitR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn fiq_mac_prot_trigger_en_bit(&self) -> FiqMacProtTriggerEnBitR {
        FiqMacProtTriggerEnBitR::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn fiq_mac_general_en_bit(&self) -> FiqMacGeneralEnBitR {
        FiqMacGeneralEnBitR::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn fiq_mac_wakeup_en_bit(&self) -> FiqMacWakeupEnBitR {
        FiqMacWakeupEnBitR::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn fiq_dpll_unlock_en_bit(&self) -> FiqDpllUnlockEnBitR {
        FiqDpllUnlockEnBitR::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29"]
    #[inline(always)]
    pub fn fiq_btdm_en_bit(&self) -> FiqBtdmEnBitR {
        FiqBtdmEnBitR::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30"]
    #[inline(always)]
    pub fn fiq_ble_en_bit(&self) -> FiqBleEnBitR {
        FiqBleEnBitR::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn fiq_bt_en_bit(&self) -> FiqBtEnBitR {
        FiqBtEnBitR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn irq_uart1_en_bit(&mut self) -> IrqUart1EnBitW<'_, InterruptEnableSpec> {
        IrqUart1EnBitW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn irq_uart2_en_bit(&mut self) -> IrqUart2EnBitW<'_, InterruptEnableSpec> {
        IrqUart2EnBitW::new(self, 1)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn irq_i2c1_en_bit(&mut self) -> IrqI2c1EnBitW<'_, InterruptEnableSpec> {
        IrqI2c1EnBitW::new(self, 2)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn irq_irda_en_bit(&mut self) -> IrqIrdaEnBitW<'_, InterruptEnableSpec> {
        IrqIrdaEnBitW::new(self, 3)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn irq_i2c2_en_bit(&mut self) -> IrqI2c2EnBitW<'_, InterruptEnableSpec> {
        IrqI2c2EnBitW::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn irq_spi_en_bit(&mut self) -> IrqSpiEnBitW<'_, InterruptEnableSpec> {
        IrqSpiEnBitW::new(self, 6)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn irq_gpio_en_bit(&mut self) -> IrqGpioEnBitW<'_, InterruptEnableSpec> {
        IrqGpioEnBitW::new(self, 7)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn irq_timer_en_bit(&mut self) -> IrqTimerEnBitW<'_, InterruptEnableSpec> {
        IrqTimerEnBitW::new(self, 8)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn irq_pwm_en_bit(&mut self) -> IrqPwmEnBitW<'_, InterruptEnableSpec> {
        IrqPwmEnBitW::new(self, 9)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn irq_saradc_en_bit(&mut self) -> IrqSaradcEnBitW<'_, InterruptEnableSpec> {
        IrqSaradcEnBitW::new(self, 11)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn irq_sdio_en_bit(&mut self) -> IrqSdioEnBitW<'_, InterruptEnableSpec> {
        IrqSdioEnBitW::new(self, 12)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn irq_security_en_bit(&mut self) -> IrqSecurityEnBitW<'_, InterruptEnableSpec> {
        IrqSecurityEnBitW::new(self, 13)
    }
    #[doc = "Bit 14"]
    #[inline(always)]
    pub fn irq_la_en_bit(&mut self) -> IrqLaEnBitW<'_, InterruptEnableSpec> {
        IrqLaEnBitW::new(self, 14)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn irq_gdma_en_bit(&mut self) -> IrqGdmaEnBitW<'_, InterruptEnableSpec> {
        IrqGdmaEnBitW::new(self, 15)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn fiq_modem_en_bit(&mut self) -> FiqModemEnBitW<'_, InterruptEnableSpec> {
        FiqModemEnBitW::new(self, 16)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn fiq_mac_tx_rx_timer_en_bit(&mut self) -> FiqMacTxRxTimerEnBitW<'_, InterruptEnableSpec> {
        FiqMacTxRxTimerEnBitW::new(self, 17)
    }
    #[doc = "Bit 18"]
    #[inline(always)]
    pub fn fiq_mac_tx_rx_misc_en_bit(&mut self) -> FiqMacTxRxMiscEnBitW<'_, InterruptEnableSpec> {
        FiqMacTxRxMiscEnBitW::new(self, 18)
    }
    #[doc = "Bit 19"]
    #[inline(always)]
    pub fn fiq_mac_rx_trigger_en_bit(&mut self) -> FiqMacRxTriggerEnBitW<'_, InterruptEnableSpec> {
        FiqMacRxTriggerEnBitW::new(self, 19)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn fiq_mac_tx_trigger_en_bit(&mut self) -> FiqMacTxTriggerEnBitW<'_, InterruptEnableSpec> {
        FiqMacTxTriggerEnBitW::new(self, 20)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn fiq_mac_prot_trigger_en_bit(&mut self) -> FiqMacProtTriggerEnBitW<'_, InterruptEnableSpec> {
        FiqMacProtTriggerEnBitW::new(self, 21)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn fiq_mac_general_en_bit(&mut self) -> FiqMacGeneralEnBitW<'_, InterruptEnableSpec> {
        FiqMacGeneralEnBitW::new(self, 22)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn fiq_mac_wakeup_en_bit(&mut self) -> FiqMacWakeupEnBitW<'_, InterruptEnableSpec> {
        FiqMacWakeupEnBitW::new(self, 26)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn fiq_dpll_unlock_en_bit(&mut self) -> FiqDpllUnlockEnBitW<'_, InterruptEnableSpec> {
        FiqDpllUnlockEnBitW::new(self, 28)
    }
    #[doc = "Bit 29"]
    #[inline(always)]
    pub fn fiq_btdm_en_bit(&mut self) -> FiqBtdmEnBitW<'_, InterruptEnableSpec> {
        FiqBtdmEnBitW::new(self, 29)
    }
    #[doc = "Bit 30"]
    #[inline(always)]
    pub fn fiq_ble_en_bit(&mut self) -> FiqBleEnBitW<'_, InterruptEnableSpec> {
        FiqBleEnBitW::new(self, 30)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn fiq_bt_en_bit(&mut self) -> FiqBtEnBitW<'_, InterruptEnableSpec> {
        FiqBtEnBitW::new(self, 31)
    }
}
#[doc = "interrupt_enable register\n\nYou can [`read`](crate::Reg::read) this register and get [`interrupt_enable::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`interrupt_enable::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct InterruptEnableSpec;
impl crate::RegisterSpec for InterruptEnableSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`interrupt_enable::R`](R) reader structure"]
impl crate::Readable for InterruptEnableSpec {}
#[doc = "`write(|w| ..)` method takes [`interrupt_enable::W`](W) writer structure"]
impl crate::Writable for InterruptEnableSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets interrupt_enable to value 0"]
impl crate::Resettable for InterruptEnableSpec {}
