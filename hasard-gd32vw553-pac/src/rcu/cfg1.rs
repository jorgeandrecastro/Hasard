#[doc = "Register `cfg1` reader"]
pub type R = crate::R<Cfg1Spec>;
#[doc = "Register `cfg1` writer"]
pub type W = crate::W<Cfg1Spec>;
#[doc = "Field `irc16mdiv` reader - < IRC16M clock divider factor for system clock"]
pub type Irc16mdivR = crate::FieldReader<u16>;
#[doc = "Field `irc16mdiv` writer - < IRC16M clock divider factor for system clock"]
pub type Irc16mdivW<'a, REG> = crate::FieldWriter<'a, REG, 9, u16>;
#[doc = "Field `bgvbit` reader - < bandGap Power adjust"]
pub type BgvbitR = crate::FieldReader;
#[doc = "Field `bgvbit` writer - < bandGap Power adjust"]
pub type BgvbitW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `rfpllcalen` reader - < RF PLL calculation enable"]
pub type RfpllcalenR = crate::BitReader;
#[doc = "Field `rfpllcalen` writer - < RF PLL calculation enable"]
pub type RfpllcalenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `rfplllock` reader - < RF PLL LOCK"]
pub type RfplllockR = crate::BitReader;
#[doc = "Field `rfplllock` writer - < RF PLL LOCK"]
pub type RfplllockW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `rfpllpu` reader - < RFPLL power on enable"]
pub type RfpllpuR = crate::BitReader;
#[doc = "Field `rfpllpu` writer - < RFPLL power on enable"]
pub type RfpllpuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ldoanapu` reader - < LDO analog power on enable for RF filter"]
pub type LdoanapuR = crate::BitReader;
#[doc = "Field `ldoanapu` writer - < LDO analog power on enable for RF filter"]
pub type LdoanapuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ldoclkpu` reader - < LDO clock power on enable for RF/ADC/DAC"]
pub type LdoclkpuR = crate::BitReader;
#[doc = "Field `ldoclkpu` writer - < LDO clock power on enable for RF/ADC/DAC"]
pub type LdoclkpuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `bgpu` reader - < bandGap power on enable"]
pub type BgpuR = crate::BitReader;
#[doc = "Field `bgpu` writer - < bandGap power on enable"]
pub type BgpuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ldo_clk_lqb` reader - < Clock LDO current bias mode"]
pub type LdoClkLqbR = crate::BitReader;
#[doc = "Field `ldo_clk_lqb` writer - < Clock LDO current bias mode"]
pub type LdoClkLqbW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ldo_ana_lqb` reader - < Analog LDO current bias mode"]
pub type LdoAnaLqbR = crate::BitReader;
#[doc = "Field `ldo_ana_lqb` writer - < Analog LDO current bias mode"]
pub type LdoAnaLqbW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `timersel` reader - < TIMER clock selection"]
pub type TimerselR = crate::BitReader;
#[doc = "Field `timersel` writer - < TIMER clock selection"]
pub type TimerselW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `i2c0sel` reader - < I2C0 clock source selection"]
pub type I2c0selR = crate::FieldReader;
#[doc = "Field `i2c0sel` writer - < I2C0 clock source selection"]
pub type I2c0selW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `usart0sel` reader - < USART0 clock source selection"]
pub type Usart0selR = crate::FieldReader;
#[doc = "Field `usart0sel` writer - < USART0 clock source selection"]
pub type Usart0selW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bits 0:8 - < IRC16M clock divider factor for system clock"]
    #[inline(always)]
    pub fn irc16mdiv(&self) -> Irc16mdivR {
        Irc16mdivR::new((self.bits & 0x01ff) as u16)
    }
    #[doc = "Bits 9:11 - < bandGap Power adjust"]
    #[inline(always)]
    pub fn bgvbit(&self) -> BgvbitR {
        BgvbitR::new(((self.bits >> 9) & 7) as u8)
    }
    #[doc = "Bit 14 - < RF PLL calculation enable"]
    #[inline(always)]
    pub fn rfpllcalen(&self) -> RfpllcalenR {
        RfpllcalenR::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - < RF PLL LOCK"]
    #[inline(always)]
    pub fn rfplllock(&self) -> RfplllockR {
        RfplllockR::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - < RFPLL power on enable"]
    #[inline(always)]
    pub fn rfpllpu(&self) -> RfpllpuR {
        RfpllpuR::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - < LDO analog power on enable for RF filter"]
    #[inline(always)]
    pub fn ldoanapu(&self) -> LdoanapuR {
        LdoanapuR::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - < LDO clock power on enable for RF/ADC/DAC"]
    #[inline(always)]
    pub fn ldoclkpu(&self) -> LdoclkpuR {
        LdoclkpuR::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - < bandGap power on enable"]
    #[inline(always)]
    pub fn bgpu(&self) -> BgpuR {
        BgpuR::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - < Clock LDO current bias mode"]
    #[inline(always)]
    pub fn ldo_clk_lqb(&self) -> LdoClkLqbR {
        LdoClkLqbR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - < Analog LDO current bias mode"]
    #[inline(always)]
    pub fn ldo_ana_lqb(&self) -> LdoAnaLqbR {
        LdoAnaLqbR::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 24 - < TIMER clock selection"]
    #[inline(always)]
    pub fn timersel(&self) -> TimerselR {
        TimerselR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bits 26:27 - < I2C0 clock source selection"]
    #[inline(always)]
    pub fn i2c0sel(&self) -> I2c0selR {
        I2c0selR::new(((self.bits >> 26) & 3) as u8)
    }
    #[doc = "Bits 30:31 - < USART0 clock source selection"]
    #[inline(always)]
    pub fn usart0sel(&self) -> Usart0selR {
        Usart0selR::new(((self.bits >> 30) & 3) as u8)
    }
}
impl W {
    #[doc = "Bits 0:8 - < IRC16M clock divider factor for system clock"]
    #[inline(always)]
    pub fn irc16mdiv(&mut self) -> Irc16mdivW<'_, Cfg1Spec> {
        Irc16mdivW::new(self, 0)
    }
    #[doc = "Bits 9:11 - < bandGap Power adjust"]
    #[inline(always)]
    pub fn bgvbit(&mut self) -> BgvbitW<'_, Cfg1Spec> {
        BgvbitW::new(self, 9)
    }
    #[doc = "Bit 14 - < RF PLL calculation enable"]
    #[inline(always)]
    pub fn rfpllcalen(&mut self) -> RfpllcalenW<'_, Cfg1Spec> {
        RfpllcalenW::new(self, 14)
    }
    #[doc = "Bit 15 - < RF PLL LOCK"]
    #[inline(always)]
    pub fn rfplllock(&mut self) -> RfplllockW<'_, Cfg1Spec> {
        RfplllockW::new(self, 15)
    }
    #[doc = "Bit 16 - < RFPLL power on enable"]
    #[inline(always)]
    pub fn rfpllpu(&mut self) -> RfpllpuW<'_, Cfg1Spec> {
        RfpllpuW::new(self, 16)
    }
    #[doc = "Bit 17 - < LDO analog power on enable for RF filter"]
    #[inline(always)]
    pub fn ldoanapu(&mut self) -> LdoanapuW<'_, Cfg1Spec> {
        LdoanapuW::new(self, 17)
    }
    #[doc = "Bit 18 - < LDO clock power on enable for RF/ADC/DAC"]
    #[inline(always)]
    pub fn ldoclkpu(&mut self) -> LdoclkpuW<'_, Cfg1Spec> {
        LdoclkpuW::new(self, 18)
    }
    #[doc = "Bit 19 - < bandGap power on enable"]
    #[inline(always)]
    pub fn bgpu(&mut self) -> BgpuW<'_, Cfg1Spec> {
        BgpuW::new(self, 19)
    }
    #[doc = "Bit 20 - < Clock LDO current bias mode"]
    #[inline(always)]
    pub fn ldo_clk_lqb(&mut self) -> LdoClkLqbW<'_, Cfg1Spec> {
        LdoClkLqbW::new(self, 20)
    }
    #[doc = "Bit 21 - < Analog LDO current bias mode"]
    #[inline(always)]
    pub fn ldo_ana_lqb(&mut self) -> LdoAnaLqbW<'_, Cfg1Spec> {
        LdoAnaLqbW::new(self, 21)
    }
    #[doc = "Bit 24 - < TIMER clock selection"]
    #[inline(always)]
    pub fn timersel(&mut self) -> TimerselW<'_, Cfg1Spec> {
        TimerselW::new(self, 24)
    }
    #[doc = "Bits 26:27 - < I2C0 clock source selection"]
    #[inline(always)]
    pub fn i2c0sel(&mut self) -> I2c0selW<'_, Cfg1Spec> {
        I2c0selW::new(self, 26)
    }
    #[doc = "Bits 30:31 - < USART0 clock source selection"]
    #[inline(always)]
    pub fn usart0sel(&mut self) -> Usart0selW<'_, Cfg1Spec> {
        Usart0selW::new(self, 30)
    }
}
#[doc = "< clock configuration register 1\n\nYou can [`read`](crate::Reg::read) this register and get [`cfg1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cfg1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Cfg1Spec;
impl crate::RegisterSpec for Cfg1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cfg1::R`](R) reader structure"]
impl crate::Readable for Cfg1Spec {}
#[doc = "`write(|w| ..)` method takes [`cfg1::W`](W) writer structure"]
impl crate::Writable for Cfg1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets cfg1 to value 0"]
impl crate::Resettable for Cfg1Spec {}
