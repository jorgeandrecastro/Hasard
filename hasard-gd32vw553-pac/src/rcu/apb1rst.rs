#[doc = "Register `apb1rst` reader"]
pub type R = crate::R<Apb1rstSpec>;
#[doc = "Register `apb1rst` writer"]
pub type W = crate::W<Apb1rstSpec>;
#[doc = "Field `timer1rst` reader - < TIMER1 reset"]
pub type Timer1rstR = crate::BitReader;
#[doc = "Field `timer1rst` writer - < TIMER1 reset"]
pub type Timer1rstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `timer2rst` reader - < TIMER2 reset"]
pub type Timer2rstR = crate::BitReader;
#[doc = "Field `timer2rst` writer - < TIMER2 reset"]
pub type Timer2rstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `timer5rst` reader - < TIMER5 reset"]
pub type Timer5rstR = crate::BitReader;
#[doc = "Field `timer5rst` writer - < TIMER5 reset"]
pub type Timer5rstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `wwdgtrst` reader - < WWDGT reset"]
pub type WwdgtrstR = crate::BitReader;
#[doc = "Field `wwdgtrst` writer - < WWDGT reset"]
pub type WwdgtrstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `rfirst` reader - < RFI reset"]
pub type RfirstR = crate::BitReader;
#[doc = "Field `rfirst` writer - < RFI reset"]
pub type RfirstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `uart1rst` reader - < UART1 reset"]
pub type Uart1rstR = crate::BitReader;
#[doc = "Field `uart1rst` writer - < UART1 reset"]
pub type Uart1rstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `usart0rst` reader - < USART0 reset"]
pub type Usart0rstR = crate::BitReader;
#[doc = "Field `usart0rst` writer - < USART0 reset"]
pub type Usart0rstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `i2c0rst` reader - < I2C0 reset"]
pub type I2c0rstR = crate::BitReader;
#[doc = "Field `i2c0rst` writer - < I2C0 reset"]
pub type I2c0rstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `i2c1rst` reader - < I2C1 reset"]
pub type I2c1rstR = crate::BitReader;
#[doc = "Field `i2c1rst` writer - < I2C1 reset"]
pub type I2c1rstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pmurst` reader - < PMU reset"]
pub type PmurstR = crate::BitReader;
#[doc = "Field `pmurst` writer - < PMU reset"]
pub type PmurstW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - < TIMER1 reset"]
    #[inline(always)]
    pub fn timer1rst(&self) -> Timer1rstR {
        Timer1rstR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - < TIMER2 reset"]
    #[inline(always)]
    pub fn timer2rst(&self) -> Timer2rstR {
        Timer2rstR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 4 - < TIMER5 reset"]
    #[inline(always)]
    pub fn timer5rst(&self) -> Timer5rstR {
        Timer5rstR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 11 - < WWDGT reset"]
    #[inline(always)]
    pub fn wwdgtrst(&self) -> WwdgtrstR {
        WwdgtrstR::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 15 - < RFI reset"]
    #[inline(always)]
    pub fn rfirst(&self) -> RfirstR {
        RfirstR::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 17 - < UART1 reset"]
    #[inline(always)]
    pub fn uart1rst(&self) -> Uart1rstR {
        Uart1rstR::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - < USART0 reset"]
    #[inline(always)]
    pub fn usart0rst(&self) -> Usart0rstR {
        Usart0rstR::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 21 - < I2C0 reset"]
    #[inline(always)]
    pub fn i2c0rst(&self) -> I2c0rstR {
        I2c0rstR::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - < I2C1 reset"]
    #[inline(always)]
    pub fn i2c1rst(&self) -> I2c1rstR {
        I2c1rstR::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 28 - < PMU reset"]
    #[inline(always)]
    pub fn pmurst(&self) -> PmurstR {
        PmurstR::new(((self.bits >> 28) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - < TIMER1 reset"]
    #[inline(always)]
    pub fn timer1rst(&mut self) -> Timer1rstW<'_, Apb1rstSpec> {
        Timer1rstW::new(self, 0)
    }
    #[doc = "Bit 1 - < TIMER2 reset"]
    #[inline(always)]
    pub fn timer2rst(&mut self) -> Timer2rstW<'_, Apb1rstSpec> {
        Timer2rstW::new(self, 1)
    }
    #[doc = "Bit 4 - < TIMER5 reset"]
    #[inline(always)]
    pub fn timer5rst(&mut self) -> Timer5rstW<'_, Apb1rstSpec> {
        Timer5rstW::new(self, 4)
    }
    #[doc = "Bit 11 - < WWDGT reset"]
    #[inline(always)]
    pub fn wwdgtrst(&mut self) -> WwdgtrstW<'_, Apb1rstSpec> {
        WwdgtrstW::new(self, 11)
    }
    #[doc = "Bit 15 - < RFI reset"]
    #[inline(always)]
    pub fn rfirst(&mut self) -> RfirstW<'_, Apb1rstSpec> {
        RfirstW::new(self, 15)
    }
    #[doc = "Bit 17 - < UART1 reset"]
    #[inline(always)]
    pub fn uart1rst(&mut self) -> Uart1rstW<'_, Apb1rstSpec> {
        Uart1rstW::new(self, 17)
    }
    #[doc = "Bit 18 - < USART0 reset"]
    #[inline(always)]
    pub fn usart0rst(&mut self) -> Usart0rstW<'_, Apb1rstSpec> {
        Usart0rstW::new(self, 18)
    }
    #[doc = "Bit 21 - < I2C0 reset"]
    #[inline(always)]
    pub fn i2c0rst(&mut self) -> I2c0rstW<'_, Apb1rstSpec> {
        I2c0rstW::new(self, 21)
    }
    #[doc = "Bit 22 - < I2C1 reset"]
    #[inline(always)]
    pub fn i2c1rst(&mut self) -> I2c1rstW<'_, Apb1rstSpec> {
        I2c1rstW::new(self, 22)
    }
    #[doc = "Bit 28 - < PMU reset"]
    #[inline(always)]
    pub fn pmurst(&mut self) -> PmurstW<'_, Apb1rstSpec> {
        PmurstW::new(self, 28)
    }
}
#[doc = "< APB1 reset register\n\nYou can [`read`](crate::Reg::read) this register and get [`apb1rst::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`apb1rst::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Apb1rstSpec;
impl crate::RegisterSpec for Apb1rstSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`apb1rst::R`](R) reader structure"]
impl crate::Readable for Apb1rstSpec {}
#[doc = "`write(|w| ..)` method takes [`apb1rst::W`](W) writer structure"]
impl crate::Writable for Apb1rstSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets apb1rst to value 0"]
impl crate::Resettable for Apb1rstSpec {}
