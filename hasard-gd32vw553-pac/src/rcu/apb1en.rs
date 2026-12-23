#[doc = "Register `apb1en` reader"]
pub type R = crate::R<Apb1enSpec>;
#[doc = "Register `apb1en` writer"]
pub type W = crate::W<Apb1enSpec>;
#[doc = "Field `timer1en` reader - < TIMER1 clock enable"]
pub type Timer1enR = crate::BitReader;
#[doc = "Field `timer1en` writer - < TIMER1 clock enable"]
pub type Timer1enW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `timer2en` reader - < TIMER2 clock enable"]
pub type Timer2enR = crate::BitReader;
#[doc = "Field `timer2en` writer - < TIMER2 clock enable"]
pub type Timer2enW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `timer5en` reader - < TIMER5 clock enable"]
pub type Timer5enR = crate::BitReader;
#[doc = "Field `timer5en` writer - < TIMER5 clock enable"]
pub type Timer5enW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `wwdgten` reader - < WWDGT clock enable"]
pub type WwdgtenR = crate::BitReader;
#[doc = "Field `wwdgten` writer - < WWDGT clock enable"]
pub type WwdgtenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `rfien` reader - < RFI clock enable"]
pub type RfienR = crate::BitReader;
#[doc = "Field `rfien` writer - < RFI clock enable"]
pub type RfienW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `uart1en` reader - < UART1 clock enable"]
pub type Uart1enR = crate::BitReader;
#[doc = "Field `uart1en` writer - < UART1 clock enable"]
pub type Uart1enW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `usart0en` reader - < USART0 clock enable"]
pub type Usart0enR = crate::BitReader;
#[doc = "Field `usart0en` writer - < USART0 clock enable"]
pub type Usart0enW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `i2c0en` reader - < I2C0 clock enable"]
pub type I2c0enR = crate::BitReader;
#[doc = "Field `i2c0en` writer - < I2C0 clock enable"]
pub type I2c0enW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `i2c1en` reader - < I2C1 clock enable"]
pub type I2c1enR = crate::BitReader;
#[doc = "Field `i2c1en` writer - < I2C1 clock enable"]
pub type I2c1enW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pmuen` reader - < PMU clock enable"]
pub type PmuenR = crate::BitReader;
#[doc = "Field `pmuen` writer - < PMU clock enable"]
pub type PmuenW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - < TIMER1 clock enable"]
    #[inline(always)]
    pub fn timer1en(&self) -> Timer1enR {
        Timer1enR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - < TIMER2 clock enable"]
    #[inline(always)]
    pub fn timer2en(&self) -> Timer2enR {
        Timer2enR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 4 - < TIMER5 clock enable"]
    #[inline(always)]
    pub fn timer5en(&self) -> Timer5enR {
        Timer5enR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 11 - < WWDGT clock enable"]
    #[inline(always)]
    pub fn wwdgten(&self) -> WwdgtenR {
        WwdgtenR::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 15 - < RFI clock enable"]
    #[inline(always)]
    pub fn rfien(&self) -> RfienR {
        RfienR::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 17 - < UART1 clock enable"]
    #[inline(always)]
    pub fn uart1en(&self) -> Uart1enR {
        Uart1enR::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - < USART0 clock enable"]
    #[inline(always)]
    pub fn usart0en(&self) -> Usart0enR {
        Usart0enR::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 21 - < I2C0 clock enable"]
    #[inline(always)]
    pub fn i2c0en(&self) -> I2c0enR {
        I2c0enR::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - < I2C1 clock enable"]
    #[inline(always)]
    pub fn i2c1en(&self) -> I2c1enR {
        I2c1enR::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 28 - < PMU clock enable"]
    #[inline(always)]
    pub fn pmuen(&self) -> PmuenR {
        PmuenR::new(((self.bits >> 28) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - < TIMER1 clock enable"]
    #[inline(always)]
    pub fn timer1en(&mut self) -> Timer1enW<'_, Apb1enSpec> {
        Timer1enW::new(self, 0)
    }
    #[doc = "Bit 1 - < TIMER2 clock enable"]
    #[inline(always)]
    pub fn timer2en(&mut self) -> Timer2enW<'_, Apb1enSpec> {
        Timer2enW::new(self, 1)
    }
    #[doc = "Bit 4 - < TIMER5 clock enable"]
    #[inline(always)]
    pub fn timer5en(&mut self) -> Timer5enW<'_, Apb1enSpec> {
        Timer5enW::new(self, 4)
    }
    #[doc = "Bit 11 - < WWDGT clock enable"]
    #[inline(always)]
    pub fn wwdgten(&mut self) -> WwdgtenW<'_, Apb1enSpec> {
        WwdgtenW::new(self, 11)
    }
    #[doc = "Bit 15 - < RFI clock enable"]
    #[inline(always)]
    pub fn rfien(&mut self) -> RfienW<'_, Apb1enSpec> {
        RfienW::new(self, 15)
    }
    #[doc = "Bit 17 - < UART1 clock enable"]
    #[inline(always)]
    pub fn uart1en(&mut self) -> Uart1enW<'_, Apb1enSpec> {
        Uart1enW::new(self, 17)
    }
    #[doc = "Bit 18 - < USART0 clock enable"]
    #[inline(always)]
    pub fn usart0en(&mut self) -> Usart0enW<'_, Apb1enSpec> {
        Usart0enW::new(self, 18)
    }
    #[doc = "Bit 21 - < I2C0 clock enable"]
    #[inline(always)]
    pub fn i2c0en(&mut self) -> I2c0enW<'_, Apb1enSpec> {
        I2c0enW::new(self, 21)
    }
    #[doc = "Bit 22 - < I2C1 clock enable"]
    #[inline(always)]
    pub fn i2c1en(&mut self) -> I2c1enW<'_, Apb1enSpec> {
        I2c1enW::new(self, 22)
    }
    #[doc = "Bit 28 - < PMU clock enable"]
    #[inline(always)]
    pub fn pmuen(&mut self) -> PmuenW<'_, Apb1enSpec> {
        PmuenW::new(self, 28)
    }
}
#[doc = "< APB1 enable register\n\nYou can [`read`](crate::Reg::read) this register and get [`apb1en::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`apb1en::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Apb1enSpec;
impl crate::RegisterSpec for Apb1enSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`apb1en::R`](R) reader structure"]
impl crate::Readable for Apb1enSpec {}
#[doc = "`write(|w| ..)` method takes [`apb1en::W`](W) writer structure"]
impl crate::Writable for Apb1enSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets apb1en to value 0"]
impl crate::Resettable for Apb1enSpec {}
