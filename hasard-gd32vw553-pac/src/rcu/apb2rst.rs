#[doc = "Register `apb2rst` reader"]
pub type R = crate::R<Apb2rstSpec>;
#[doc = "Register `apb2rst` writer"]
pub type W = crate::W<Apb2rstSpec>;
#[doc = "Field `timer0rst` reader - < TIMER0 reset"]
pub type Timer0rstR = crate::BitReader;
#[doc = "Field `timer0rst` writer - < TIMER0 reset"]
pub type Timer0rstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `uart2rst` reader - < UART2 reset"]
pub type Uart2rstR = crate::BitReader;
#[doc = "Field `uart2rst` writer - < UART2 reset"]
pub type Uart2rstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `adcrst` reader - < ADC reset"]
pub type AdcrstR = crate::BitReader;
#[doc = "Field `adcrst` writer - < ADC reset"]
pub type AdcrstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `spirst` reader - < SPI reset"]
pub type SpirstR = crate::BitReader;
#[doc = "Field `spirst` writer - < SPI reset"]
pub type SpirstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `syscfgrst` reader - < SYSCFG reset"]
pub type SyscfgrstR = crate::BitReader;
#[doc = "Field `syscfgrst` writer - < SYSCFG reset"]
pub type SyscfgrstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `timer15rst` reader - < TIMER15 reset"]
pub type Timer15rstR = crate::BitReader;
#[doc = "Field `timer15rst` writer - < TIMER15 reset"]
pub type Timer15rstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `timer16rst` reader - < TIMER16 reset"]
pub type Timer16rstR = crate::BitReader;
#[doc = "Field `timer16rst` writer - < TIMER16 reset"]
pub type Timer16rstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `rfrst` reader - < RF reset"]
pub type RfrstR = crate::BitReader;
#[doc = "Field `rfrst` writer - < RF reset"]
pub type RfrstW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - < TIMER0 reset"]
    #[inline(always)]
    pub fn timer0rst(&self) -> Timer0rstR {
        Timer0rstR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 4 - < UART2 reset"]
    #[inline(always)]
    pub fn uart2rst(&self) -> Uart2rstR {
        Uart2rstR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 8 - < ADC reset"]
    #[inline(always)]
    pub fn adcrst(&self) -> AdcrstR {
        AdcrstR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 12 - < SPI reset"]
    #[inline(always)]
    pub fn spirst(&self) -> SpirstR {
        SpirstR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 14 - < SYSCFG reset"]
    #[inline(always)]
    pub fn syscfgrst(&self) -> SyscfgrstR {
        SyscfgrstR::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 17 - < TIMER15 reset"]
    #[inline(always)]
    pub fn timer15rst(&self) -> Timer15rstR {
        Timer15rstR::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - < TIMER16 reset"]
    #[inline(always)]
    pub fn timer16rst(&self) -> Timer16rstR {
        Timer16rstR::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 31 - < RF reset"]
    #[inline(always)]
    pub fn rfrst(&self) -> RfrstR {
        RfrstR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - < TIMER0 reset"]
    #[inline(always)]
    pub fn timer0rst(&mut self) -> Timer0rstW<'_, Apb2rstSpec> {
        Timer0rstW::new(self, 0)
    }
    #[doc = "Bit 4 - < UART2 reset"]
    #[inline(always)]
    pub fn uart2rst(&mut self) -> Uart2rstW<'_, Apb2rstSpec> {
        Uart2rstW::new(self, 4)
    }
    #[doc = "Bit 8 - < ADC reset"]
    #[inline(always)]
    pub fn adcrst(&mut self) -> AdcrstW<'_, Apb2rstSpec> {
        AdcrstW::new(self, 8)
    }
    #[doc = "Bit 12 - < SPI reset"]
    #[inline(always)]
    pub fn spirst(&mut self) -> SpirstW<'_, Apb2rstSpec> {
        SpirstW::new(self, 12)
    }
    #[doc = "Bit 14 - < SYSCFG reset"]
    #[inline(always)]
    pub fn syscfgrst(&mut self) -> SyscfgrstW<'_, Apb2rstSpec> {
        SyscfgrstW::new(self, 14)
    }
    #[doc = "Bit 17 - < TIMER15 reset"]
    #[inline(always)]
    pub fn timer15rst(&mut self) -> Timer15rstW<'_, Apb2rstSpec> {
        Timer15rstW::new(self, 17)
    }
    #[doc = "Bit 18 - < TIMER16 reset"]
    #[inline(always)]
    pub fn timer16rst(&mut self) -> Timer16rstW<'_, Apb2rstSpec> {
        Timer16rstW::new(self, 18)
    }
    #[doc = "Bit 31 - < RF reset"]
    #[inline(always)]
    pub fn rfrst(&mut self) -> RfrstW<'_, Apb2rstSpec> {
        RfrstW::new(self, 31)
    }
}
#[doc = "< APB2 reset register\n\nYou can [`read`](crate::Reg::read) this register and get [`apb2rst::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`apb2rst::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Apb2rstSpec;
impl crate::RegisterSpec for Apb2rstSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`apb2rst::R`](R) reader structure"]
impl crate::Readable for Apb2rstSpec {}
#[doc = "`write(|w| ..)` method takes [`apb2rst::W`](W) writer structure"]
impl crate::Writable for Apb2rstSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets apb2rst to value 0"]
impl crate::Resettable for Apb2rstSpec {}
