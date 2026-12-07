#[doc = "Register `rs485_transmit` reader"]
pub type R = crate::R<Rs485TransmitSpec>;
#[doc = "Register `rs485_transmit` writer"]
pub type W = crate::W<Rs485TransmitSpec>;
#[doc = "RS-485 transceiver mode enable\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Function {
    #[doc = "1: Enable RS-485 transceiver mode\n\n The peripheral is connected to RS-485 transceiver, and RTS signal output becomes Driver Enable (DE) signal."]
    Enable = 1,
    #[doc = "0: Disable RS-485 transceiver mode\n\n The peripheral operates as normal UART."]
    Disable = 0,
}
impl From<Function> for bool {
    #[inline(always)]
    fn from(variant: Function) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `function` reader - RS-485 transceiver mode enable"]
pub type FunctionR = crate::BitReader<Function>;
impl FunctionR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Function {
        match self.bits {
            true => Function::Enable,
            false => Function::Disable,
        }
    }
    #[doc = "Enable RS-485 transceiver mode\n\n The peripheral is connected to RS-485 transceiver, and RTS signal output becomes Driver Enable (DE) signal."]
    #[inline(always)]
    pub fn is_enable(&self) -> bool {
        *self == Function::Enable
    }
    #[doc = "Disable RS-485 transceiver mode\n\n The peripheral operates as normal UART."]
    #[inline(always)]
    pub fn is_disable(&self) -> bool {
        *self == Function::Disable
    }
}
#[doc = "Field `function` writer - RS-485 transceiver mode enable"]
pub type FunctionW<'a, REG> = crate::BitWriter<'a, REG, Function>;
impl<'a, REG> FunctionW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable RS-485 transceiver mode\n\n The peripheral is connected to RS-485 transceiver, and RTS signal output becomes Driver Enable (DE) signal."]
    #[inline(always)]
    pub fn enable(self) -> &'a mut crate::W<REG> {
        self.variant(Function::Enable)
    }
    #[doc = "Disable RS-485 transceiver mode\n\n The peripheral operates as normal UART."]
    #[inline(always)]
    pub fn disable(self) -> &'a mut crate::W<REG> {
        self.variant(Function::Disable)
    }
}
#[doc = "RS-485 pin polarity of Driver Enable (DE) pin\n\nValue on reset: 1"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Polarity {
    #[doc = "1: Driver Enable (DE) pin is active high"]
    ActiveHigh = 1,
    #[doc = "0: Driver Enable (DE) pin is active low"]
    ActiveLow = 0,
}
impl From<Polarity> for bool {
    #[inline(always)]
    fn from(variant: Polarity) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `polarity` reader - RS-485 pin polarity of Driver Enable (DE) pin"]
pub type PolarityR = crate::BitReader<Polarity>;
impl PolarityR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Polarity {
        match self.bits {
            true => Polarity::ActiveHigh,
            false => Polarity::ActiveLow,
        }
    }
    #[doc = "Driver Enable (DE) pin is active high"]
    #[inline(always)]
    pub fn is_active_high(&self) -> bool {
        *self == Polarity::ActiveHigh
    }
    #[doc = "Driver Enable (DE) pin is active low"]
    #[inline(always)]
    pub fn is_active_low(&self) -> bool {
        *self == Polarity::ActiveLow
    }
}
#[doc = "Field `polarity` writer - RS-485 pin polarity of Driver Enable (DE) pin"]
pub type PolarityW<'a, REG> = crate::BitWriter<'a, REG, Polarity>;
impl<'a, REG> PolarityW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Driver Enable (DE) pin is active high"]
    #[inline(always)]
    pub fn active_high(self) -> &'a mut crate::W<REG> {
        self.variant(Polarity::ActiveHigh)
    }
    #[doc = "Driver Enable (DE) pin is active low"]
    #[inline(always)]
    pub fn active_low(self) -> &'a mut crate::W<REG> {
        self.variant(Polarity::ActiveLow)
    }
}
impl R {
    #[doc = "Bit 0 - RS-485 transceiver mode enable"]
    #[inline(always)]
    pub fn function(&self) -> FunctionR {
        FunctionR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - RS-485 pin polarity of Driver Enable (DE) pin"]
    #[inline(always)]
    pub fn polarity(&self) -> PolarityR {
        PolarityR::new(((self.bits >> 1) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - RS-485 transceiver mode enable"]
    #[inline(always)]
    pub fn function(&mut self) -> FunctionW<'_, Rs485TransmitSpec> {
        FunctionW::new(self, 0)
    }
    #[doc = "Bit 1 - RS-485 pin polarity of Driver Enable (DE) pin"]
    #[inline(always)]
    pub fn polarity(&mut self) -> PolarityW<'_, Rs485TransmitSpec> {
        PolarityW::new(self, 1)
    }
}
#[doc = "RS-485 mode transmit configuration\n\nYou can [`read`](crate::Reg::read) this register and get [`rs485_transmit::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rs485_transmit::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Rs485TransmitSpec;
impl crate::RegisterSpec for Rs485TransmitSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rs485_transmit::R`](R) reader structure"]
impl crate::Readable for Rs485TransmitSpec {}
#[doc = "`write(|w| ..)` method takes [`rs485_transmit::W`](W) writer structure"]
impl crate::Writable for Rs485TransmitSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets rs485_transmit to value 0x02"]
impl crate::Resettable for Rs485TransmitSpec {
    const RESET_VALUE: u32 = 0x02;
}
