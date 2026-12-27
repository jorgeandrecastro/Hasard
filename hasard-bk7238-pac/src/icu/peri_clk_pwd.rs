#[doc = "Register `peri_clk_pwd` reader"]
pub type R = crate::R<PeriClkPwdSpec>;
#[doc = "Register `peri_clk_pwd` writer"]
pub type W = crate::W<PeriClkPwdSpec>;
#[doc = "Field `pwd_uart1_clk` reader - "]
pub type PwdUart1ClkR = crate::BitReader;
#[doc = "Field `pwd_uart1_clk` writer - "]
pub type PwdUart1ClkW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pwd_uart2_clk` reader - "]
pub type PwdUart2ClkR = crate::BitReader;
#[doc = "Field `pwd_uart2_clk` writer - "]
pub type PwdUart2ClkW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pwd_i2c1_clk` reader - "]
pub type PwdI2c1ClkR = crate::BitReader;
#[doc = "Field `pwd_i2c1_clk` writer - "]
pub type PwdI2c1ClkW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pwd_irda_clk` reader - "]
pub type PwdIrdaClkR = crate::BitReader;
#[doc = "Field `pwd_irda_clk` writer - "]
pub type PwdIrdaClkW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pwd_i2c2_clk` reader - "]
pub type PwdI2c2ClkR = crate::BitReader;
#[doc = "Field `pwd_i2c2_clk` writer - "]
pub type PwdI2c2ClkW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pwd_spi_clk` reader - "]
pub type PwdSpiClkR = crate::BitReader;
#[doc = "Field `pwd_spi_clk` writer - "]
pub type PwdSpiClkW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pwd_saradc_clk` reader - "]
pub type PwdSaradcClkR = crate::BitReader;
#[doc = "Field `pwd_saradc_clk` writer - "]
pub type PwdSaradcClkW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pwd_arm_watchdog_clk` reader - "]
pub type PwdArmWatchdogClkR = crate::BitReader;
#[doc = "Field `pwd_arm_watchdog_clk` writer - "]
pub type PwdArmWatchdogClkW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pwd_pwm0_clk` reader - "]
pub type PwdPwm0ClkR = crate::BitReader;
#[doc = "Field `pwd_pwm0_clk` writer - "]
pub type PwdPwm0ClkW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pwd_pwm1_clk` reader - "]
pub type PwdPwm1ClkR = crate::BitReader;
#[doc = "Field `pwd_pwm1_clk` writer - "]
pub type PwdPwm1ClkW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pwd_pwm2_clk` reader - "]
pub type PwdPwm2ClkR = crate::BitReader;
#[doc = "Field `pwd_pwm2_clk` writer - "]
pub type PwdPwm2ClkW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pwd_pwm3_clk` reader - "]
pub type PwdPwm3ClkR = crate::BitReader;
#[doc = "Field `pwd_pwm3_clk` writer - "]
pub type PwdPwm3ClkW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pwd_pwm4_clk` reader - "]
pub type PwdPwm4ClkR = crate::BitReader;
#[doc = "Field `pwd_pwm4_clk` writer - "]
pub type PwdPwm4ClkW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pwd_pwm5_clk` reader - "]
pub type PwdPwm5ClkR = crate::BitReader;
#[doc = "Field `pwd_pwm5_clk` writer - "]
pub type PwdPwm5ClkW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pwd_gdma_clk` reader - "]
pub type PwdGdmaClkR = crate::BitReader;
#[doc = "Field `pwd_gdma_clk` writer - "]
pub type PwdGdmaClkW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pwd_tl410_watchdog` reader - "]
pub type PwdTl410WatchdogR = crate::BitReader;
#[doc = "Field `pwd_tl410_watchdog` writer - "]
pub type PwdTl410WatchdogW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pwd_sdio_clk` reader - "]
pub type PwdSdioClkR = crate::BitReader;
#[doc = "Field `pwd_sdio_clk` writer - "]
pub type PwdSdioClkW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pwd_timer_26m_clk` reader - "]
pub type PwdTimer26mClkR = crate::BitReader;
#[doc = "Field `pwd_timer_26m_clk` writer - "]
pub type PwdTimer26mClkW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pwd_timer_32k_clk` reader - "]
pub type PwdTimer32kClkR = crate::BitReader;
#[doc = "Field `pwd_timer_32k_clk` writer - "]
pub type PwdTimer32kClkW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn pwd_uart1_clk(&self) -> PwdUart1ClkR {
        PwdUart1ClkR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn pwd_uart2_clk(&self) -> PwdUart2ClkR {
        PwdUart2ClkR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn pwd_i2c1_clk(&self) -> PwdI2c1ClkR {
        PwdI2c1ClkR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn pwd_irda_clk(&self) -> PwdIrdaClkR {
        PwdIrdaClkR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn pwd_i2c2_clk(&self) -> PwdI2c2ClkR {
        PwdI2c2ClkR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn pwd_spi_clk(&self) -> PwdSpiClkR {
        PwdSpiClkR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn pwd_saradc_clk(&self) -> PwdSaradcClkR {
        PwdSaradcClkR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn pwd_arm_watchdog_clk(&self) -> PwdArmWatchdogClkR {
        PwdArmWatchdogClkR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn pwd_pwm0_clk(&self) -> PwdPwm0ClkR {
        PwdPwm0ClkR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn pwd_pwm1_clk(&self) -> PwdPwm1ClkR {
        PwdPwm1ClkR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn pwd_pwm2_clk(&self) -> PwdPwm2ClkR {
        PwdPwm2ClkR::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn pwd_pwm3_clk(&self) -> PwdPwm3ClkR {
        PwdPwm3ClkR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn pwd_pwm4_clk(&self) -> PwdPwm4ClkR {
        PwdPwm4ClkR::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14"]
    #[inline(always)]
    pub fn pwd_pwm5_clk(&self) -> PwdPwm5ClkR {
        PwdPwm5ClkR::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn pwd_gdma_clk(&self) -> PwdGdmaClkR {
        PwdGdmaClkR::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn pwd_tl410_watchdog(&self) -> PwdTl410WatchdogR {
        PwdTl410WatchdogR::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn pwd_sdio_clk(&self) -> PwdSdioClkR {
        PwdSdioClkR::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn pwd_timer_26m_clk(&self) -> PwdTimer26mClkR {
        PwdTimer26mClkR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn pwd_timer_32k_clk(&self) -> PwdTimer32kClkR {
        PwdTimer32kClkR::new(((self.bits >> 21) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn pwd_uart1_clk(&mut self) -> PwdUart1ClkW<'_, PeriClkPwdSpec> {
        PwdUart1ClkW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn pwd_uart2_clk(&mut self) -> PwdUart2ClkW<'_, PeriClkPwdSpec> {
        PwdUart2ClkW::new(self, 1)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn pwd_i2c1_clk(&mut self) -> PwdI2c1ClkW<'_, PeriClkPwdSpec> {
        PwdI2c1ClkW::new(self, 2)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn pwd_irda_clk(&mut self) -> PwdIrdaClkW<'_, PeriClkPwdSpec> {
        PwdIrdaClkW::new(self, 3)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn pwd_i2c2_clk(&mut self) -> PwdI2c2ClkW<'_, PeriClkPwdSpec> {
        PwdI2c2ClkW::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn pwd_spi_clk(&mut self) -> PwdSpiClkW<'_, PeriClkPwdSpec> {
        PwdSpiClkW::new(self, 6)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn pwd_saradc_clk(&mut self) -> PwdSaradcClkW<'_, PeriClkPwdSpec> {
        PwdSaradcClkW::new(self, 7)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn pwd_arm_watchdog_clk(&mut self) -> PwdArmWatchdogClkW<'_, PeriClkPwdSpec> {
        PwdArmWatchdogClkW::new(self, 8)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn pwd_pwm0_clk(&mut self) -> PwdPwm0ClkW<'_, PeriClkPwdSpec> {
        PwdPwm0ClkW::new(self, 9)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn pwd_pwm1_clk(&mut self) -> PwdPwm1ClkW<'_, PeriClkPwdSpec> {
        PwdPwm1ClkW::new(self, 10)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn pwd_pwm2_clk(&mut self) -> PwdPwm2ClkW<'_, PeriClkPwdSpec> {
        PwdPwm2ClkW::new(self, 11)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn pwd_pwm3_clk(&mut self) -> PwdPwm3ClkW<'_, PeriClkPwdSpec> {
        PwdPwm3ClkW::new(self, 12)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn pwd_pwm4_clk(&mut self) -> PwdPwm4ClkW<'_, PeriClkPwdSpec> {
        PwdPwm4ClkW::new(self, 13)
    }
    #[doc = "Bit 14"]
    #[inline(always)]
    pub fn pwd_pwm5_clk(&mut self) -> PwdPwm5ClkW<'_, PeriClkPwdSpec> {
        PwdPwm5ClkW::new(self, 14)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn pwd_gdma_clk(&mut self) -> PwdGdmaClkW<'_, PeriClkPwdSpec> {
        PwdGdmaClkW::new(self, 15)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn pwd_tl410_watchdog(&mut self) -> PwdTl410WatchdogW<'_, PeriClkPwdSpec> {
        PwdTl410WatchdogW::new(self, 16)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn pwd_sdio_clk(&mut self) -> PwdSdioClkW<'_, PeriClkPwdSpec> {
        PwdSdioClkW::new(self, 17)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn pwd_timer_26m_clk(&mut self) -> PwdTimer26mClkW<'_, PeriClkPwdSpec> {
        PwdTimer26mClkW::new(self, 20)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn pwd_timer_32k_clk(&mut self) -> PwdTimer32kClkW<'_, PeriClkPwdSpec> {
        PwdTimer32kClkW::new(self, 21)
    }
}
#[doc = "peri_clk_pwd register\n\nYou can [`read`](crate::Reg::read) this register and get [`peri_clk_pwd::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`peri_clk_pwd::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PeriClkPwdSpec;
impl crate::RegisterSpec for PeriClkPwdSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`peri_clk_pwd::R`](R) reader structure"]
impl crate::Readable for PeriClkPwdSpec {}
#[doc = "`write(|w| ..)` method takes [`peri_clk_pwd::W`](W) writer structure"]
impl crate::Writable for PeriClkPwdSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets peri_clk_pwd to value 0"]
impl crate::Resettable for PeriClkPwdSpec {}
