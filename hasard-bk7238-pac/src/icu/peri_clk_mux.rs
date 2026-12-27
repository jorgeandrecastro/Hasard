#[doc = "Register `peri_clk_mux` reader"]
pub type R = crate::R<PeriClkMuxSpec>;
#[doc = "Register `peri_clk_mux` writer"]
pub type W = crate::W<PeriClkMuxSpec>;
#[doc = "Field `peri_clk_uart1` reader - "]
pub type PeriClkUart1R = crate::BitReader;
#[doc = "Field `peri_clk_uart1` writer - "]
pub type PeriClkUart1W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `peri_clk_uart2` reader - "]
pub type PeriClkUart2R = crate::BitReader;
#[doc = "Field `peri_clk_uart2` writer - "]
pub type PeriClkUart2W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `peri_clk_i2c1` reader - "]
pub type PeriClkI2c1R = crate::BitReader;
#[doc = "Field `peri_clk_i2c1` writer - "]
pub type PeriClkI2c1W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `peri_clk_irda` reader - "]
pub type PeriClkIrdaR = crate::BitReader;
#[doc = "Field `peri_clk_irda` writer - "]
pub type PeriClkIrdaW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `peri_clk_i2c2` reader - "]
pub type PeriClkI2c2R = crate::BitReader;
#[doc = "Field `peri_clk_i2c2` writer - "]
pub type PeriClkI2c2W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `peri_clk_saradc` reader - "]
pub type PeriClkSaradcR = crate::BitReader;
#[doc = "Field `peri_clk_saradc` writer - "]
pub type PeriClkSaradcW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `peri_clk_spi` reader - "]
pub type PeriClkSpiR = crate::BitReader;
#[doc = "Field `peri_clk_spi` writer - "]
pub type PeriClkSpiW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `peri_clk_pwms` reader - "]
pub type PeriClkPwmsR = crate::BitReader;
#[doc = "Field `peri_clk_pwms` writer - "]
pub type PeriClkPwmsW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `peri_clk_sdio` reader - "]
pub type PeriClkSdioR = crate::BitReader;
#[doc = "Field `peri_clk_sdio` writer - "]
pub type PeriClkSdioW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `peri_clk_efuse` reader - "]
pub type PeriClkEfuseR = crate::BitReader;
#[doc = "Field `peri_clk_efuse` writer - "]
pub type PeriClkEfuseW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `qspi_clk_mux` reader - "]
pub type QspiClkMuxR = crate::FieldReader;
#[doc = "Field `qspi_clk_mux` writer - "]
pub type QspiClkMuxW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `dco_clk_div` reader - "]
pub type DcoClkDivR = crate::FieldReader;
#[doc = "Field `dco_clk_div` writer - "]
pub type DcoClkDivW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `pmu_clk_div` reader - "]
pub type PmuClkDivR = crate::FieldReader;
#[doc = "Field `pmu_clk_div` writer - "]
pub type PmuClkDivW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn peri_clk_uart1(&self) -> PeriClkUart1R {
        PeriClkUart1R::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn peri_clk_uart2(&self) -> PeriClkUart2R {
        PeriClkUart2R::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn peri_clk_i2c1(&self) -> PeriClkI2c1R {
        PeriClkI2c1R::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn peri_clk_irda(&self) -> PeriClkIrdaR {
        PeriClkIrdaR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn peri_clk_i2c2(&self) -> PeriClkI2c2R {
        PeriClkI2c2R::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn peri_clk_saradc(&self) -> PeriClkSaradcR {
        PeriClkSaradcR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn peri_clk_spi(&self) -> PeriClkSpiR {
        PeriClkSpiR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn peri_clk_pwms(&self) -> PeriClkPwmsR {
        PeriClkPwmsR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn peri_clk_sdio(&self) -> PeriClkSdioR {
        PeriClkSdioR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn peri_clk_efuse(&self) -> PeriClkEfuseR {
        PeriClkEfuseR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bits 16:17"]
    #[inline(always)]
    pub fn qspi_clk_mux(&self) -> QspiClkMuxR {
        QspiClkMuxR::new(((self.bits >> 16) & 3) as u8)
    }
    #[doc = "Bits 18:19"]
    #[inline(always)]
    pub fn dco_clk_div(&self) -> DcoClkDivR {
        DcoClkDivR::new(((self.bits >> 18) & 3) as u8)
    }
    #[doc = "Bits 20:21"]
    #[inline(always)]
    pub fn pmu_clk_div(&self) -> PmuClkDivR {
        PmuClkDivR::new(((self.bits >> 20) & 3) as u8)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn peri_clk_uart1(&mut self) -> PeriClkUart1W<'_, PeriClkMuxSpec> {
        PeriClkUart1W::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn peri_clk_uart2(&mut self) -> PeriClkUart2W<'_, PeriClkMuxSpec> {
        PeriClkUart2W::new(self, 1)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn peri_clk_i2c1(&mut self) -> PeriClkI2c1W<'_, PeriClkMuxSpec> {
        PeriClkI2c1W::new(self, 2)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn peri_clk_irda(&mut self) -> PeriClkIrdaW<'_, PeriClkMuxSpec> {
        PeriClkIrdaW::new(self, 3)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn peri_clk_i2c2(&mut self) -> PeriClkI2c2W<'_, PeriClkMuxSpec> {
        PeriClkI2c2W::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn peri_clk_saradc(&mut self) -> PeriClkSaradcW<'_, PeriClkMuxSpec> {
        PeriClkSaradcW::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn peri_clk_spi(&mut self) -> PeriClkSpiW<'_, PeriClkMuxSpec> {
        PeriClkSpiW::new(self, 6)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn peri_clk_pwms(&mut self) -> PeriClkPwmsW<'_, PeriClkMuxSpec> {
        PeriClkPwmsW::new(self, 7)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn peri_clk_sdio(&mut self) -> PeriClkSdioW<'_, PeriClkMuxSpec> {
        PeriClkSdioW::new(self, 8)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn peri_clk_efuse(&mut self) -> PeriClkEfuseW<'_, PeriClkMuxSpec> {
        PeriClkEfuseW::new(self, 9)
    }
    #[doc = "Bits 16:17"]
    #[inline(always)]
    pub fn qspi_clk_mux(&mut self) -> QspiClkMuxW<'_, PeriClkMuxSpec> {
        QspiClkMuxW::new(self, 16)
    }
    #[doc = "Bits 18:19"]
    #[inline(always)]
    pub fn dco_clk_div(&mut self) -> DcoClkDivW<'_, PeriClkMuxSpec> {
        DcoClkDivW::new(self, 18)
    }
    #[doc = "Bits 20:21"]
    #[inline(always)]
    pub fn pmu_clk_div(&mut self) -> PmuClkDivW<'_, PeriClkMuxSpec> {
        PmuClkDivW::new(self, 20)
    }
}
#[doc = "peri_clk_mux register\n\nYou can [`read`](crate::Reg::read) this register and get [`peri_clk_mux::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`peri_clk_mux::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PeriClkMuxSpec;
impl crate::RegisterSpec for PeriClkMuxSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`peri_clk_mux::R`](R) reader structure"]
impl crate::Readable for PeriClkMuxSpec {}
#[doc = "`write(|w| ..)` method takes [`peri_clk_mux::W`](W) writer structure"]
impl crate::Writable for PeriClkMuxSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets peri_clk_mux to value 0"]
impl crate::Resettable for PeriClkMuxSpec {}
