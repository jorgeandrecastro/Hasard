#[doc = "Register `arm_wakeup_en` reader"]
pub type R = crate::R<ArmWakeupEnSpec>;
#[doc = "Register `arm_wakeup_en` writer"]
pub type W = crate::W<ArmWakeupEnSpec>;
#[doc = "Field `uart1_arm_wakeup_en_bit` reader - "]
pub type Uart1ArmWakeupEnBitR = crate::BitReader;
#[doc = "Field `uart1_arm_wakeup_en_bit` writer - "]
pub type Uart1ArmWakeupEnBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `uart2_arm_wakeup_en_bit` reader - "]
pub type Uart2ArmWakeupEnBitR = crate::BitReader;
#[doc = "Field `uart2_arm_wakeup_en_bit` writer - "]
pub type Uart2ArmWakeupEnBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `i2c1_arm_wakeup_en_bit` reader - "]
pub type I2c1ArmWakeupEnBitR = crate::BitReader;
#[doc = "Field `i2c1_arm_wakeup_en_bit` writer - "]
pub type I2c1ArmWakeupEnBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `irda_arm_wakeup_en_bit` reader - "]
pub type IrdaArmWakeupEnBitR = crate::BitReader;
#[doc = "Field `irda_arm_wakeup_en_bit` writer - "]
pub type IrdaArmWakeupEnBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `i2s_pcm_arm_wakeup_en_bit` reader - "]
pub type I2sPcmArmWakeupEnBitR = crate::BitReader;
#[doc = "Field `i2s_pcm_arm_wakeup_en_bit` writer - "]
pub type I2sPcmArmWakeupEnBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `i2c2_arm_wakeup_en_bit` reader - "]
pub type I2c2ArmWakeupEnBitR = crate::BitReader;
#[doc = "Field `i2c2_arm_wakeup_en_bit` writer - "]
pub type I2c2ArmWakeupEnBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `spi_arm_wakeup_en_bit` reader - "]
pub type SpiArmWakeupEnBitR = crate::BitReader;
#[doc = "Field `spi_arm_wakeup_en_bit` writer - "]
pub type SpiArmWakeupEnBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `gpio_arm_wakeup_en_bit` reader - "]
pub type GpioArmWakeupEnBitR = crate::BitReader;
#[doc = "Field `gpio_arm_wakeup_en_bit` writer - "]
pub type GpioArmWakeupEnBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `timer_arm_wakeup_en_bit` reader - "]
pub type TimerArmWakeupEnBitR = crate::BitReader;
#[doc = "Field `timer_arm_wakeup_en_bit` writer - "]
pub type TimerArmWakeupEnBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pwm_arm_wakeup_en_bit` reader - "]
pub type PwmArmWakeupEnBitR = crate::BitReader;
#[doc = "Field `pwm_arm_wakeup_en_bit` writer - "]
pub type PwmArmWakeupEnBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `saradc_arm_wakeup_en_bit` reader - "]
pub type SaradcArmWakeupEnBitR = crate::BitReader;
#[doc = "Field `saradc_arm_wakeup_en_bit` writer - "]
pub type SaradcArmWakeupEnBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `sdio_arm_wakeup_en_bit` reader - "]
pub type SdioArmWakeupEnBitR = crate::BitReader;
#[doc = "Field `sdio_arm_wakeup_en_bit` writer - "]
pub type SdioArmWakeupEnBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `security_arm_wakeup_en_bit` reader - "]
pub type SecurityArmWakeupEnBitR = crate::BitReader;
#[doc = "Field `security_arm_wakeup_en_bit` writer - "]
pub type SecurityArmWakeupEnBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `la_arm_wakeup_en_bit` reader - "]
pub type LaArmWakeupEnBitR = crate::BitReader;
#[doc = "Field `la_arm_wakeup_en_bit` writer - "]
pub type LaArmWakeupEnBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `generdma_arm_wakeup_en_bit` reader - "]
pub type GenerdmaArmWakeupEnBitR = crate::BitReader;
#[doc = "Field `generdma_arm_wakeup_en_bit` writer - "]
pub type GenerdmaArmWakeupEnBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `modem_arm_wakeup_en_bit` reader - "]
pub type ModemArmWakeupEnBitR = crate::BitReader;
#[doc = "Field `modem_arm_wakeup_en_bit` writer - "]
pub type ModemArmWakeupEnBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `mac_tx_rx_timer_arm_wakeup_en_bit` reader - "]
pub type MacTxRxTimerArmWakeupEnBitR = crate::BitReader;
#[doc = "Field `mac_tx_rx_timer_arm_wakeup_en_bit` writer - "]
pub type MacTxRxTimerArmWakeupEnBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `mac_tx_rx_misc_arm_wakeup_en_bit` reader - "]
pub type MacTxRxMiscArmWakeupEnBitR = crate::BitReader;
#[doc = "Field `mac_tx_rx_misc_arm_wakeup_en_bit` writer - "]
pub type MacTxRxMiscArmWakeupEnBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `mac_rx_trigger_arm_wakeup_en_bit` reader - "]
pub type MacRxTriggerArmWakeupEnBitR = crate::BitReader;
#[doc = "Field `mac_rx_trigger_arm_wakeup_en_bit` writer - "]
pub type MacRxTriggerArmWakeupEnBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `mac_tx_trigger_arm_wakeup_en_bit` reader - "]
pub type MacTxTriggerArmWakeupEnBitR = crate::BitReader;
#[doc = "Field `mac_tx_trigger_arm_wakeup_en_bit` writer - "]
pub type MacTxTriggerArmWakeupEnBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `mac_prot_trigger_arm_wakeup_en_bit` reader - "]
pub type MacProtTriggerArmWakeupEnBitR = crate::BitReader;
#[doc = "Field `mac_prot_trigger_arm_wakeup_en_bit` writer - "]
pub type MacProtTriggerArmWakeupEnBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `mac_general_arm_wakeup_en_bit` reader - "]
pub type MacGeneralArmWakeupEnBitR = crate::BitReader;
#[doc = "Field `mac_general_arm_wakeup_en_bit` writer - "]
pub type MacGeneralArmWakeupEnBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `mac_arm_wakeup_en_bit` reader - "]
pub type MacArmWakeupEnBitR = crate::BitReader;
#[doc = "Field `mac_arm_wakeup_en_bit` writer - "]
pub type MacArmWakeupEnBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `dpll_wakeup_en_bit` reader - "]
pub type DpllWakeupEnBitR = crate::BitReader;
#[doc = "Field `dpll_wakeup_en_bit` writer - "]
pub type DpllWakeupEnBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `btdm_wakeup_en_bit` reader - "]
pub type BtdmWakeupEnBitR = crate::BitReader;
#[doc = "Field `btdm_wakeup_en_bit` writer - "]
pub type BtdmWakeupEnBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ble_wakeup_en_bit` reader - "]
pub type BleWakeupEnBitR = crate::BitReader;
#[doc = "Field `ble_wakeup_en_bit` writer - "]
pub type BleWakeupEnBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `bt_wakeup_en_bit` reader - "]
pub type BtWakeupEnBitR = crate::BitReader;
#[doc = "Field `bt_wakeup_en_bit` writer - "]
pub type BtWakeupEnBitW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn uart1_arm_wakeup_en_bit(&self) -> Uart1ArmWakeupEnBitR {
        Uart1ArmWakeupEnBitR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn uart2_arm_wakeup_en_bit(&self) -> Uart2ArmWakeupEnBitR {
        Uart2ArmWakeupEnBitR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn i2c1_arm_wakeup_en_bit(&self) -> I2c1ArmWakeupEnBitR {
        I2c1ArmWakeupEnBitR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn irda_arm_wakeup_en_bit(&self) -> IrdaArmWakeupEnBitR {
        IrdaArmWakeupEnBitR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn i2s_pcm_arm_wakeup_en_bit(&self) -> I2sPcmArmWakeupEnBitR {
        I2sPcmArmWakeupEnBitR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn i2c2_arm_wakeup_en_bit(&self) -> I2c2ArmWakeupEnBitR {
        I2c2ArmWakeupEnBitR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn spi_arm_wakeup_en_bit(&self) -> SpiArmWakeupEnBitR {
        SpiArmWakeupEnBitR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn gpio_arm_wakeup_en_bit(&self) -> GpioArmWakeupEnBitR {
        GpioArmWakeupEnBitR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn timer_arm_wakeup_en_bit(&self) -> TimerArmWakeupEnBitR {
        TimerArmWakeupEnBitR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn pwm_arm_wakeup_en_bit(&self) -> PwmArmWakeupEnBitR {
        PwmArmWakeupEnBitR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn saradc_arm_wakeup_en_bit(&self) -> SaradcArmWakeupEnBitR {
        SaradcArmWakeupEnBitR::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn sdio_arm_wakeup_en_bit(&self) -> SdioArmWakeupEnBitR {
        SdioArmWakeupEnBitR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn security_arm_wakeup_en_bit(&self) -> SecurityArmWakeupEnBitR {
        SecurityArmWakeupEnBitR::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14"]
    #[inline(always)]
    pub fn la_arm_wakeup_en_bit(&self) -> LaArmWakeupEnBitR {
        LaArmWakeupEnBitR::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn generdma_arm_wakeup_en_bit(&self) -> GenerdmaArmWakeupEnBitR {
        GenerdmaArmWakeupEnBitR::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn modem_arm_wakeup_en_bit(&self) -> ModemArmWakeupEnBitR {
        ModemArmWakeupEnBitR::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn mac_tx_rx_timer_arm_wakeup_en_bit(&self) -> MacTxRxTimerArmWakeupEnBitR {
        MacTxRxTimerArmWakeupEnBitR::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18"]
    #[inline(always)]
    pub fn mac_tx_rx_misc_arm_wakeup_en_bit(&self) -> MacTxRxMiscArmWakeupEnBitR {
        MacTxRxMiscArmWakeupEnBitR::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19"]
    #[inline(always)]
    pub fn mac_rx_trigger_arm_wakeup_en_bit(&self) -> MacRxTriggerArmWakeupEnBitR {
        MacRxTriggerArmWakeupEnBitR::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn mac_tx_trigger_arm_wakeup_en_bit(&self) -> MacTxTriggerArmWakeupEnBitR {
        MacTxTriggerArmWakeupEnBitR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn mac_prot_trigger_arm_wakeup_en_bit(&self) -> MacProtTriggerArmWakeupEnBitR {
        MacProtTriggerArmWakeupEnBitR::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn mac_general_arm_wakeup_en_bit(&self) -> MacGeneralArmWakeupEnBitR {
        MacGeneralArmWakeupEnBitR::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn mac_arm_wakeup_en_bit(&self) -> MacArmWakeupEnBitR {
        MacArmWakeupEnBitR::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn dpll_wakeup_en_bit(&self) -> DpllWakeupEnBitR {
        DpllWakeupEnBitR::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29"]
    #[inline(always)]
    pub fn btdm_wakeup_en_bit(&self) -> BtdmWakeupEnBitR {
        BtdmWakeupEnBitR::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30"]
    #[inline(always)]
    pub fn ble_wakeup_en_bit(&self) -> BleWakeupEnBitR {
        BleWakeupEnBitR::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn bt_wakeup_en_bit(&self) -> BtWakeupEnBitR {
        BtWakeupEnBitR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn uart1_arm_wakeup_en_bit(&mut self) -> Uart1ArmWakeupEnBitW<'_, ArmWakeupEnSpec> {
        Uart1ArmWakeupEnBitW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn uart2_arm_wakeup_en_bit(&mut self) -> Uart2ArmWakeupEnBitW<'_, ArmWakeupEnSpec> {
        Uart2ArmWakeupEnBitW::new(self, 1)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn i2c1_arm_wakeup_en_bit(&mut self) -> I2c1ArmWakeupEnBitW<'_, ArmWakeupEnSpec> {
        I2c1ArmWakeupEnBitW::new(self, 2)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn irda_arm_wakeup_en_bit(&mut self) -> IrdaArmWakeupEnBitW<'_, ArmWakeupEnSpec> {
        IrdaArmWakeupEnBitW::new(self, 3)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn i2s_pcm_arm_wakeup_en_bit(&mut self) -> I2sPcmArmWakeupEnBitW<'_, ArmWakeupEnSpec> {
        I2sPcmArmWakeupEnBitW::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn i2c2_arm_wakeup_en_bit(&mut self) -> I2c2ArmWakeupEnBitW<'_, ArmWakeupEnSpec> {
        I2c2ArmWakeupEnBitW::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn spi_arm_wakeup_en_bit(&mut self) -> SpiArmWakeupEnBitW<'_, ArmWakeupEnSpec> {
        SpiArmWakeupEnBitW::new(self, 6)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn gpio_arm_wakeup_en_bit(&mut self) -> GpioArmWakeupEnBitW<'_, ArmWakeupEnSpec> {
        GpioArmWakeupEnBitW::new(self, 7)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn timer_arm_wakeup_en_bit(&mut self) -> TimerArmWakeupEnBitW<'_, ArmWakeupEnSpec> {
        TimerArmWakeupEnBitW::new(self, 8)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn pwm_arm_wakeup_en_bit(&mut self) -> PwmArmWakeupEnBitW<'_, ArmWakeupEnSpec> {
        PwmArmWakeupEnBitW::new(self, 9)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn saradc_arm_wakeup_en_bit(&mut self) -> SaradcArmWakeupEnBitW<'_, ArmWakeupEnSpec> {
        SaradcArmWakeupEnBitW::new(self, 11)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn sdio_arm_wakeup_en_bit(&mut self) -> SdioArmWakeupEnBitW<'_, ArmWakeupEnSpec> {
        SdioArmWakeupEnBitW::new(self, 12)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn security_arm_wakeup_en_bit(&mut self) -> SecurityArmWakeupEnBitW<'_, ArmWakeupEnSpec> {
        SecurityArmWakeupEnBitW::new(self, 13)
    }
    #[doc = "Bit 14"]
    #[inline(always)]
    pub fn la_arm_wakeup_en_bit(&mut self) -> LaArmWakeupEnBitW<'_, ArmWakeupEnSpec> {
        LaArmWakeupEnBitW::new(self, 14)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn generdma_arm_wakeup_en_bit(&mut self) -> GenerdmaArmWakeupEnBitW<'_, ArmWakeupEnSpec> {
        GenerdmaArmWakeupEnBitW::new(self, 15)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn modem_arm_wakeup_en_bit(&mut self) -> ModemArmWakeupEnBitW<'_, ArmWakeupEnSpec> {
        ModemArmWakeupEnBitW::new(self, 16)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn mac_tx_rx_timer_arm_wakeup_en_bit(&mut self) -> MacTxRxTimerArmWakeupEnBitW<'_, ArmWakeupEnSpec> {
        MacTxRxTimerArmWakeupEnBitW::new(self, 17)
    }
    #[doc = "Bit 18"]
    #[inline(always)]
    pub fn mac_tx_rx_misc_arm_wakeup_en_bit(&mut self) -> MacTxRxMiscArmWakeupEnBitW<'_, ArmWakeupEnSpec> {
        MacTxRxMiscArmWakeupEnBitW::new(self, 18)
    }
    #[doc = "Bit 19"]
    #[inline(always)]
    pub fn mac_rx_trigger_arm_wakeup_en_bit(&mut self) -> MacRxTriggerArmWakeupEnBitW<'_, ArmWakeupEnSpec> {
        MacRxTriggerArmWakeupEnBitW::new(self, 19)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn mac_tx_trigger_arm_wakeup_en_bit(&mut self) -> MacTxTriggerArmWakeupEnBitW<'_, ArmWakeupEnSpec> {
        MacTxTriggerArmWakeupEnBitW::new(self, 20)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn mac_prot_trigger_arm_wakeup_en_bit(&mut self) -> MacProtTriggerArmWakeupEnBitW<'_, ArmWakeupEnSpec> {
        MacProtTriggerArmWakeupEnBitW::new(self, 21)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn mac_general_arm_wakeup_en_bit(&mut self) -> MacGeneralArmWakeupEnBitW<'_, ArmWakeupEnSpec> {
        MacGeneralArmWakeupEnBitW::new(self, 22)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn mac_arm_wakeup_en_bit(&mut self) -> MacArmWakeupEnBitW<'_, ArmWakeupEnSpec> {
        MacArmWakeupEnBitW::new(self, 26)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn dpll_wakeup_en_bit(&mut self) -> DpllWakeupEnBitW<'_, ArmWakeupEnSpec> {
        DpllWakeupEnBitW::new(self, 28)
    }
    #[doc = "Bit 29"]
    #[inline(always)]
    pub fn btdm_wakeup_en_bit(&mut self) -> BtdmWakeupEnBitW<'_, ArmWakeupEnSpec> {
        BtdmWakeupEnBitW::new(self, 29)
    }
    #[doc = "Bit 30"]
    #[inline(always)]
    pub fn ble_wakeup_en_bit(&mut self) -> BleWakeupEnBitW<'_, ArmWakeupEnSpec> {
        BleWakeupEnBitW::new(self, 30)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn bt_wakeup_en_bit(&mut self) -> BtWakeupEnBitW<'_, ArmWakeupEnSpec> {
        BtWakeupEnBitW::new(self, 31)
    }
}
#[doc = "arm_wakeup_en register\n\nYou can [`read`](crate::Reg::read) this register and get [`arm_wakeup_en::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`arm_wakeup_en::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ArmWakeupEnSpec;
impl crate::RegisterSpec for ArmWakeupEnSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`arm_wakeup_en::R`](R) reader structure"]
impl crate::Readable for ArmWakeupEnSpec {}
#[doc = "`write(|w| ..)` method takes [`arm_wakeup_en::W`](W) writer structure"]
impl crate::Writable for ArmWakeupEnSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets arm_wakeup_en to value 0"]
impl crate::Resettable for ArmWakeupEnSpec {}
