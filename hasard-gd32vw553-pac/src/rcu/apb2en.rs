#[doc = "Register `apb2en` reader"]
pub type R = crate::R<Apb2enSpec>;
#[doc = "Register `apb2en` writer"]
pub type W = crate::W<Apb2enSpec>;
#[doc = "Field `timer0en` reader - < TIMER0 clock enable"]
pub type Timer0enR = crate::BitReader;
#[doc = "Field `timer0en` writer - < TIMER0 clock enable"]
pub type Timer0enW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `uart2en` reader - < UART2 clock enable"]
pub type Uart2enR = crate::BitReader;
#[doc = "Field `uart2en` writer - < UART2 clock enable"]
pub type Uart2enW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `adcen` reader - < ADC clock enable"]
pub type AdcenR = crate::BitReader;
#[doc = "Field `adcen` writer - < ADC clock enable"]
pub type AdcenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `spien` reader - < SPI clock enable"]
pub type SpienR = crate::BitReader;
#[doc = "Field `spien` writer - < SPI clock enable"]
pub type SpienW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `syscfgen` reader - < SYSCFG clock enable"]
pub type SyscfgenR = crate::BitReader;
#[doc = "Field `syscfgen` writer - < SYSCFG clock enable"]
pub type SyscfgenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `timer15en` reader - < TIMER15 clock enable"]
pub type Timer15enR = crate::BitReader;
#[doc = "Field `timer15en` writer - < TIMER15 clock enable"]
pub type Timer15enW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `timer16en` reader - < TIMER16 clock enable"]
pub type Timer16enR = crate::BitReader;
#[doc = "Field `timer16en` writer - < TIMER16 clock enable"]
pub type Timer16enW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `rfen` reader - < RF clock enable"]
pub type RfenR = crate::BitReader;
#[doc = "Field `rfen` writer - < RF clock enable"]
pub type RfenW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - < TIMER0 clock enable"]
    #[inline(always)]
    pub fn timer0en(&self) -> Timer0enR {
        Timer0enR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 4 - < UART2 clock enable"]
    #[inline(always)]
    pub fn uart2en(&self) -> Uart2enR {
        Uart2enR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 8 - < ADC clock enable"]
    #[inline(always)]
    pub fn adcen(&self) -> AdcenR {
        AdcenR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 12 - < SPI clock enable"]
    #[inline(always)]
    pub fn spien(&self) -> SpienR {
        SpienR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 14 - < SYSCFG clock enable"]
    #[inline(always)]
    pub fn syscfgen(&self) -> SyscfgenR {
        SyscfgenR::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 17 - < TIMER15 clock enable"]
    #[inline(always)]
    pub fn timer15en(&self) -> Timer15enR {
        Timer15enR::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - < TIMER16 clock enable"]
    #[inline(always)]
    pub fn timer16en(&self) -> Timer16enR {
        Timer16enR::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 31 - < RF clock enable"]
    #[inline(always)]
    pub fn rfen(&self) -> RfenR {
        RfenR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - < TIMER0 clock enable"]
    #[inline(always)]
    pub fn timer0en(&mut self) -> Timer0enW<'_, Apb2enSpec> {
        Timer0enW::new(self, 0)
    }
    #[doc = "Bit 4 - < UART2 clock enable"]
    #[inline(always)]
    pub fn uart2en(&mut self) -> Uart2enW<'_, Apb2enSpec> {
        Uart2enW::new(self, 4)
    }
    #[doc = "Bit 8 - < ADC clock enable"]
    #[inline(always)]
    pub fn adcen(&mut self) -> AdcenW<'_, Apb2enSpec> {
        AdcenW::new(self, 8)
    }
    #[doc = "Bit 12 - < SPI clock enable"]
    #[inline(always)]
    pub fn spien(&mut self) -> SpienW<'_, Apb2enSpec> {
        SpienW::new(self, 12)
    }
    #[doc = "Bit 14 - < SYSCFG clock enable"]
    #[inline(always)]
    pub fn syscfgen(&mut self) -> SyscfgenW<'_, Apb2enSpec> {
        SyscfgenW::new(self, 14)
    }
    #[doc = "Bit 17 - < TIMER15 clock enable"]
    #[inline(always)]
    pub fn timer15en(&mut self) -> Timer15enW<'_, Apb2enSpec> {
        Timer15enW::new(self, 17)
    }
    #[doc = "Bit 18 - < TIMER16 clock enable"]
    #[inline(always)]
    pub fn timer16en(&mut self) -> Timer16enW<'_, Apb2enSpec> {
        Timer16enW::new(self, 18)
    }
    #[doc = "Bit 31 - < RF clock enable"]
    #[inline(always)]
    pub fn rfen(&mut self) -> RfenW<'_, Apb2enSpec> {
        RfenW::new(self, 31)
    }
}
#[doc = "< APB2 enable register\n\nYou can [`read`](crate::Reg::read) this register and get [`apb2en::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`apb2en::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Apb2enSpec;
impl crate::RegisterSpec for Apb2enSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`apb2en::R`](R) reader structure"]
impl crate::Readable for Apb2enSpec {}
#[doc = "`write(|w| ..)` method takes [`apb2en::W`](W) writer structure"]
impl crate::Writable for Apb2enSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets apb2en to value 0"]
impl crate::Resettable for Apb2enSpec {}
