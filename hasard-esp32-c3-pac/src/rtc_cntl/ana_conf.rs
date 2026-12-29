#[doc = "Register `ANA_CONF` reader"]
pub type R = crate::R<AnaConfSpec>;
#[doc = "Register `ANA_CONF` writer"]
pub type W = crate::W<AnaConfSpec>;
#[doc = "Field `RESET_POR_FORCE_PD` reader - force no bypass i2c power on reset"]
pub type ResetPorForcePdR = crate::BitReader;
#[doc = "Field `RESET_POR_FORCE_PD` writer - force no bypass i2c power on reset"]
pub type ResetPorForcePdW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RESET_POR_FORCE_PU` reader - force bypass i2c power on reset"]
pub type ResetPorForcePuR = crate::BitReader;
#[doc = "Field `RESET_POR_FORCE_PU` writer - force bypass i2c power on reset"]
pub type ResetPorForcePuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `GLITCH_RST_EN` reader - enable glitch reset"]
pub type GlitchRstEnR = crate::BitReader;
#[doc = "Field `GLITCH_RST_EN` writer - enable glitch reset"]
pub type GlitchRstEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SAR_I2C_PU` reader - PLLA force power up"]
pub type SarI2cPuR = crate::BitReader;
#[doc = "Field `SAR_I2C_PU` writer - PLLA force power up"]
pub type SarI2cPuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PLLA_FORCE_PD` reader - PLLA force power down"]
pub type PllaForcePdR = crate::BitReader;
#[doc = "Field `PLLA_FORCE_PD` writer - PLLA force power down"]
pub type PllaForcePdW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PLLA_FORCE_PU` reader - PLLA force power up"]
pub type PllaForcePuR = crate::BitReader;
#[doc = "Field `PLLA_FORCE_PU` writer - PLLA force power up"]
pub type PllaForcePuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `BBPLL_CAL_SLP_START` reader - start BBPLL calibration during sleep"]
pub type BbpllCalSlpStartR = crate::BitReader;
#[doc = "Field `BBPLL_CAL_SLP_START` writer - start BBPLL calibration during sleep"]
pub type BbpllCalSlpStartW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PVTMON_PU` reader - 1: PVTMON power up"]
pub type PvtmonPuR = crate::BitReader;
#[doc = "Field `PVTMON_PU` writer - 1: PVTMON power up"]
pub type PvtmonPuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `TXRF_I2C_PU` reader - 1: TXRF_I2C power up"]
pub type TxrfI2cPuR = crate::BitReader;
#[doc = "Field `TXRF_I2C_PU` writer - 1: TXRF_I2C power up"]
pub type TxrfI2cPuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RFRX_PBUS_PU` reader - 1: RFRX_PBUS power up"]
pub type RfrxPbusPuR = crate::BitReader;
#[doc = "Field `RFRX_PBUS_PU` writer - 1: RFRX_PBUS power up"]
pub type RfrxPbusPuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CKGEN_I2C_PU` reader - 1: CKGEN_I2C power up"]
pub type CkgenI2cPuR = crate::BitReader;
#[doc = "Field `CKGEN_I2C_PU` writer - 1: CKGEN_I2C power up"]
pub type CkgenI2cPuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PLL_I2C_PU` reader - power up pll i2c"]
pub type PllI2cPuR = crate::BitReader;
#[doc = "Field `PLL_I2C_PU` writer - power up pll i2c"]
pub type PllI2cPuW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 18 - force no bypass i2c power on reset"]
    #[inline(always)]
    pub fn reset_por_force_pd(&self) -> ResetPorForcePdR {
        ResetPorForcePdR::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - force bypass i2c power on reset"]
    #[inline(always)]
    pub fn reset_por_force_pu(&self) -> ResetPorForcePuR {
        ResetPorForcePuR::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - enable glitch reset"]
    #[inline(always)]
    pub fn glitch_rst_en(&self) -> GlitchRstEnR {
        GlitchRstEnR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 22 - PLLA force power up"]
    #[inline(always)]
    pub fn sar_i2c_pu(&self) -> SarI2cPuR {
        SarI2cPuR::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - PLLA force power down"]
    #[inline(always)]
    pub fn plla_force_pd(&self) -> PllaForcePdR {
        PllaForcePdR::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - PLLA force power up"]
    #[inline(always)]
    pub fn plla_force_pu(&self) -> PllaForcePuR {
        PllaForcePuR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - start BBPLL calibration during sleep"]
    #[inline(always)]
    pub fn bbpll_cal_slp_start(&self) -> BbpllCalSlpStartR {
        BbpllCalSlpStartR::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - 1: PVTMON power up"]
    #[inline(always)]
    pub fn pvtmon_pu(&self) -> PvtmonPuR {
        PvtmonPuR::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - 1: TXRF_I2C power up"]
    #[inline(always)]
    pub fn txrf_i2c_pu(&self) -> TxrfI2cPuR {
        TxrfI2cPuR::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - 1: RFRX_PBUS power up"]
    #[inline(always)]
    pub fn rfrx_pbus_pu(&self) -> RfrxPbusPuR {
        RfrxPbusPuR::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 30 - 1: CKGEN_I2C power up"]
    #[inline(always)]
    pub fn ckgen_i2c_pu(&self) -> CkgenI2cPuR {
        CkgenI2cPuR::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - power up pll i2c"]
    #[inline(always)]
    pub fn pll_i2c_pu(&self) -> PllI2cPuR {
        PllI2cPuR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 18 - force no bypass i2c power on reset"]
    #[inline(always)]
    pub fn reset_por_force_pd(&mut self) -> ResetPorForcePdW<'_, AnaConfSpec> {
        ResetPorForcePdW::new(self, 18)
    }
    #[doc = "Bit 19 - force bypass i2c power on reset"]
    #[inline(always)]
    pub fn reset_por_force_pu(&mut self) -> ResetPorForcePuW<'_, AnaConfSpec> {
        ResetPorForcePuW::new(self, 19)
    }
    #[doc = "Bit 20 - enable glitch reset"]
    #[inline(always)]
    pub fn glitch_rst_en(&mut self) -> GlitchRstEnW<'_, AnaConfSpec> {
        GlitchRstEnW::new(self, 20)
    }
    #[doc = "Bit 22 - PLLA force power up"]
    #[inline(always)]
    pub fn sar_i2c_pu(&mut self) -> SarI2cPuW<'_, AnaConfSpec> {
        SarI2cPuW::new(self, 22)
    }
    #[doc = "Bit 23 - PLLA force power down"]
    #[inline(always)]
    pub fn plla_force_pd(&mut self) -> PllaForcePdW<'_, AnaConfSpec> {
        PllaForcePdW::new(self, 23)
    }
    #[doc = "Bit 24 - PLLA force power up"]
    #[inline(always)]
    pub fn plla_force_pu(&mut self) -> PllaForcePuW<'_, AnaConfSpec> {
        PllaForcePuW::new(self, 24)
    }
    #[doc = "Bit 25 - start BBPLL calibration during sleep"]
    #[inline(always)]
    pub fn bbpll_cal_slp_start(&mut self) -> BbpllCalSlpStartW<'_, AnaConfSpec> {
        BbpllCalSlpStartW::new(self, 25)
    }
    #[doc = "Bit 26 - 1: PVTMON power up"]
    #[inline(always)]
    pub fn pvtmon_pu(&mut self) -> PvtmonPuW<'_, AnaConfSpec> {
        PvtmonPuW::new(self, 26)
    }
    #[doc = "Bit 27 - 1: TXRF_I2C power up"]
    #[inline(always)]
    pub fn txrf_i2c_pu(&mut self) -> TxrfI2cPuW<'_, AnaConfSpec> {
        TxrfI2cPuW::new(self, 27)
    }
    #[doc = "Bit 28 - 1: RFRX_PBUS power up"]
    #[inline(always)]
    pub fn rfrx_pbus_pu(&mut self) -> RfrxPbusPuW<'_, AnaConfSpec> {
        RfrxPbusPuW::new(self, 28)
    }
    #[doc = "Bit 30 - 1: CKGEN_I2C power up"]
    #[inline(always)]
    pub fn ckgen_i2c_pu(&mut self) -> CkgenI2cPuW<'_, AnaConfSpec> {
        CkgenI2cPuW::new(self, 30)
    }
    #[doc = "Bit 31 - power up pll i2c"]
    #[inline(always)]
    pub fn pll_i2c_pu(&mut self) -> PllI2cPuW<'_, AnaConfSpec> {
        PllI2cPuW::new(self, 31)
    }
}
#[doc = "rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`ana_conf::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ana_conf::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct AnaConfSpec;
impl crate::RegisterSpec for AnaConfSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ana_conf::R`](R) reader structure"]
impl crate::Readable for AnaConfSpec {}
#[doc = "`write(|w| ..)` method takes [`ana_conf::W`](W) writer structure"]
impl crate::Writable for AnaConfSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ANA_CONF to value 0x00c4_0000"]
impl crate::Resettable for AnaConfSpec {
    const RESET_VALUE: u32 = 0x00c4_0000;
}
