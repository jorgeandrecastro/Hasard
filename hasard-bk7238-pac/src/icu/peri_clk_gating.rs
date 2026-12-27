#[doc = "Register `peri_clk_gating` reader"]
pub type R = crate::R<PeriClkGatingSpec>;
#[doc = "Register `peri_clk_gating` writer"]
pub type W = crate::W<PeriClkGatingSpec>;
#[doc = "Field `clkgate_disable_icu_apb` reader - "]
pub type ClkgateDisableIcuApbR = crate::BitReader;
#[doc = "Field `clkgate_disable_icu_apb` writer - "]
pub type ClkgateDisableIcuApbW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `clkgate_disable_uart1_apb` reader - "]
pub type ClkgateDisableUart1ApbR = crate::BitReader;
#[doc = "Field `clkgate_disable_uart1_apb` writer - "]
pub type ClkgateDisableUart1ApbW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `clkgate_disable_uart2_apb` reader - "]
pub type ClkgateDisableUart2ApbR = crate::BitReader;
#[doc = "Field `clkgate_disable_uart2_apb` writer - "]
pub type ClkgateDisableUart2ApbW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `clkgate_disable_i2c1_apb` reader - "]
pub type ClkgateDisableI2c1ApbR = crate::BitReader;
#[doc = "Field `clkgate_disable_i2c1_apb` writer - "]
pub type ClkgateDisableI2c1ApbW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `clkgate_disable_irda_apb` reader - "]
pub type ClkgateDisableIrdaApbR = crate::BitReader;
#[doc = "Field `clkgate_disable_irda_apb` writer - "]
pub type ClkgateDisableIrdaApbW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `clkgate_disable_i2s_pcm_apb` reader - "]
pub type ClkgateDisableI2sPcmApbR = crate::BitReader;
#[doc = "Field `clkgate_disable_i2s_pcm_apb` writer - "]
pub type ClkgateDisableI2sPcmApbW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `clkgate_disable_i2c2_apb` reader - "]
pub type ClkgateDisableI2c2ApbR = crate::BitReader;
#[doc = "Field `clkgate_disable_i2c2_apb` writer - "]
pub type ClkgateDisableI2c2ApbW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `clkgate_disable_spi_apb` reader - "]
pub type ClkgateDisableSpiApbR = crate::BitReader;
#[doc = "Field `clkgate_disable_spi_apb` writer - "]
pub type ClkgateDisableSpiApbW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `clkgate_disable_gpio_apb` reader - "]
pub type ClkgateDisableGpioApbR = crate::BitReader;
#[doc = "Field `clkgate_disable_gpio_apb` writer - "]
pub type ClkgateDisableGpioApbW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `clkgate_disable_watchdog_apb` reader - "]
pub type ClkgateDisableWatchdogApbR = crate::BitReader;
#[doc = "Field `clkgate_disable_watchdog_apb` writer - "]
pub type ClkgateDisableWatchdogApbW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `clkgate_disable_timer_apb` reader - "]
pub type ClkgateDisableTimerApbR = crate::BitReader;
#[doc = "Field `clkgate_disable_timer_apb` writer - "]
pub type ClkgateDisableTimerApbW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `clkgate_disable_pwm_apb` reader - "]
pub type ClkgateDisablePwmApbR = crate::BitReader;
#[doc = "Field `clkgate_disable_pwm_apb` writer - "]
pub type ClkgateDisablePwmApbW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `clkgate_disable_saradc_apb` reader - "]
pub type ClkgateDisableSaradcApbR = crate::BitReader;
#[doc = "Field `clkgate_disable_saradc_apb` writer - "]
pub type ClkgateDisableSaradcApbW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `clkgate_disable_sdio_ahb` reader - "]
pub type ClkgateDisableSdioAhbR = crate::BitReader;
#[doc = "Field `clkgate_disable_sdio_ahb` writer - "]
pub type ClkgateDisableSdioAhbW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `clkgate_disable_mac_ahb` reader - "]
pub type ClkgateDisableMacAhbR = crate::BitReader;
#[doc = "Field `clkgate_disable_mac_ahb` writer - "]
pub type ClkgateDisableMacAhbW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn clkgate_disable_icu_apb(&self) -> ClkgateDisableIcuApbR {
        ClkgateDisableIcuApbR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn clkgate_disable_uart1_apb(&self) -> ClkgateDisableUart1ApbR {
        ClkgateDisableUart1ApbR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn clkgate_disable_uart2_apb(&self) -> ClkgateDisableUart2ApbR {
        ClkgateDisableUart2ApbR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn clkgate_disable_i2c1_apb(&self) -> ClkgateDisableI2c1ApbR {
        ClkgateDisableI2c1ApbR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn clkgate_disable_irda_apb(&self) -> ClkgateDisableIrdaApbR {
        ClkgateDisableIrdaApbR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn clkgate_disable_i2s_pcm_apb(&self) -> ClkgateDisableI2sPcmApbR {
        ClkgateDisableI2sPcmApbR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn clkgate_disable_i2c2_apb(&self) -> ClkgateDisableI2c2ApbR {
        ClkgateDisableI2c2ApbR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn clkgate_disable_spi_apb(&self) -> ClkgateDisableSpiApbR {
        ClkgateDisableSpiApbR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn clkgate_disable_gpio_apb(&self) -> ClkgateDisableGpioApbR {
        ClkgateDisableGpioApbR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn clkgate_disable_watchdog_apb(&self) -> ClkgateDisableWatchdogApbR {
        ClkgateDisableWatchdogApbR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn clkgate_disable_timer_apb(&self) -> ClkgateDisableTimerApbR {
        ClkgateDisableTimerApbR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn clkgate_disable_pwm_apb(&self) -> ClkgateDisablePwmApbR {
        ClkgateDisablePwmApbR::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn clkgate_disable_saradc_apb(&self) -> ClkgateDisableSaradcApbR {
        ClkgateDisableSaradcApbR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn clkgate_disable_sdio_ahb(&self) -> ClkgateDisableSdioAhbR {
        ClkgateDisableSdioAhbR::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn clkgate_disable_mac_ahb(&self) -> ClkgateDisableMacAhbR {
        ClkgateDisableMacAhbR::new(((self.bits >> 16) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn clkgate_disable_icu_apb(&mut self) -> ClkgateDisableIcuApbW<'_, PeriClkGatingSpec> {
        ClkgateDisableIcuApbW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn clkgate_disable_uart1_apb(&mut self) -> ClkgateDisableUart1ApbW<'_, PeriClkGatingSpec> {
        ClkgateDisableUart1ApbW::new(self, 1)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn clkgate_disable_uart2_apb(&mut self) -> ClkgateDisableUart2ApbW<'_, PeriClkGatingSpec> {
        ClkgateDisableUart2ApbW::new(self, 2)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn clkgate_disable_i2c1_apb(&mut self) -> ClkgateDisableI2c1ApbW<'_, PeriClkGatingSpec> {
        ClkgateDisableI2c1ApbW::new(self, 3)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn clkgate_disable_irda_apb(&mut self) -> ClkgateDisableIrdaApbW<'_, PeriClkGatingSpec> {
        ClkgateDisableIrdaApbW::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn clkgate_disable_i2s_pcm_apb(&mut self) -> ClkgateDisableI2sPcmApbW<'_, PeriClkGatingSpec> {
        ClkgateDisableI2sPcmApbW::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn clkgate_disable_i2c2_apb(&mut self) -> ClkgateDisableI2c2ApbW<'_, PeriClkGatingSpec> {
        ClkgateDisableI2c2ApbW::new(self, 6)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn clkgate_disable_spi_apb(&mut self) -> ClkgateDisableSpiApbW<'_, PeriClkGatingSpec> {
        ClkgateDisableSpiApbW::new(self, 7)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn clkgate_disable_gpio_apb(&mut self) -> ClkgateDisableGpioApbW<'_, PeriClkGatingSpec> {
        ClkgateDisableGpioApbW::new(self, 8)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn clkgate_disable_watchdog_apb(&mut self) -> ClkgateDisableWatchdogApbW<'_, PeriClkGatingSpec> {
        ClkgateDisableWatchdogApbW::new(self, 9)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn clkgate_disable_timer_apb(&mut self) -> ClkgateDisableTimerApbW<'_, PeriClkGatingSpec> {
        ClkgateDisableTimerApbW::new(self, 10)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn clkgate_disable_pwm_apb(&mut self) -> ClkgateDisablePwmApbW<'_, PeriClkGatingSpec> {
        ClkgateDisablePwmApbW::new(self, 11)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn clkgate_disable_saradc_apb(&mut self) -> ClkgateDisableSaradcApbW<'_, PeriClkGatingSpec> {
        ClkgateDisableSaradcApbW::new(self, 12)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn clkgate_disable_sdio_ahb(&mut self) -> ClkgateDisableSdioAhbW<'_, PeriClkGatingSpec> {
        ClkgateDisableSdioAhbW::new(self, 13)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn clkgate_disable_mac_ahb(&mut self) -> ClkgateDisableMacAhbW<'_, PeriClkGatingSpec> {
        ClkgateDisableMacAhbW::new(self, 16)
    }
}
#[doc = "peri_clk_gating register\n\nYou can [`read`](crate::Reg::read) this register and get [`peri_clk_gating::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`peri_clk_gating::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PeriClkGatingSpec;
impl crate::RegisterSpec for PeriClkGatingSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`peri_clk_gating::R`](R) reader structure"]
impl crate::Readable for PeriClkGatingSpec {}
#[doc = "`write(|w| ..)` method takes [`peri_clk_gating::W`](W) writer structure"]
impl crate::Writable for PeriClkGatingSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets peri_clk_gating to value 0"]
impl crate::Resettable for PeriClkGatingSpec {}
