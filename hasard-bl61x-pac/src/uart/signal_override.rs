#[doc = "Register `signal_override` reader"]
pub type R = crate::R<SignalOverrideSpec>;
#[doc = "Register `signal_override` writer"]
pub type W = crate::W<SignalOverrideSpec>;
#[doc = "Field `transmit_signal` reader - Enable manual override of transmit signal"]
pub use RtsSignalR as TransmitSignalR;
#[doc = "Field `transmit_signal` writer - Enable manual override of transmit signal"]
pub use RtsSignalW as TransmitSignalW;
#[doc = "Field `transmit_value` reader - Value to override transmit signal if override is enabled"]
pub use RtsValueR as TransmitValueR;
#[doc = "Field `transmit_value` writer - Value to override transmit signal if override is enabled"]
pub use RtsValueW as TransmitValueW;
#[doc = "Enable manual override of Request-to-Send flow control signal\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OverrideEnable {
    #[doc = "1: Enable manual override of this signal"]
    Enable = 1,
    #[doc = "0: Disable manual override of this signal"]
    Disable = 0,
}
impl From<OverrideEnable> for bool {
    #[inline(always)]
    fn from(variant: OverrideEnable) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `rts_signal` reader - Enable manual override of Request-to-Send flow control signal"]
pub type RtsSignalR = crate::BitReader<OverrideEnable>;
impl RtsSignalR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> OverrideEnable {
        match self.bits {
            true => OverrideEnable::Enable,
            false => OverrideEnable::Disable,
        }
    }
    #[doc = "Enable manual override of this signal"]
    #[inline(always)]
    pub fn is_enable(&self) -> bool {
        *self == OverrideEnable::Enable
    }
    #[doc = "Disable manual override of this signal"]
    #[inline(always)]
    pub fn is_disable(&self) -> bool {
        *self == OverrideEnable::Disable
    }
}
#[doc = "Field `rts_signal` writer - Enable manual override of Request-to-Send flow control signal"]
pub type RtsSignalW<'a, REG> = crate::BitWriter<'a, REG, OverrideEnable>;
impl<'a, REG> RtsSignalW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable manual override of this signal"]
    #[inline(always)]
    pub fn enable(self) -> &'a mut crate::W<REG> {
        self.variant(OverrideEnable::Enable)
    }
    #[doc = "Disable manual override of this signal"]
    #[inline(always)]
    pub fn disable(self) -> &'a mut crate::W<REG> {
        self.variant(OverrideEnable::Disable)
    }
}
#[doc = "Value to override Request-to-Send signal if override is enabled\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SignalAssert {
    #[doc = "1: Assert this signal"]
    High = 1,
    #[doc = "0: Deassert this signal"]
    Low = 0,
}
impl From<SignalAssert> for bool {
    #[inline(always)]
    fn from(variant: SignalAssert) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `rts_value` reader - Value to override Request-to-Send signal if override is enabled"]
pub type RtsValueR = crate::BitReader<SignalAssert>;
impl RtsValueR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> SignalAssert {
        match self.bits {
            true => SignalAssert::High,
            false => SignalAssert::Low,
        }
    }
    #[doc = "Assert this signal"]
    #[inline(always)]
    pub fn is_high(&self) -> bool {
        *self == SignalAssert::High
    }
    #[doc = "Deassert this signal"]
    #[inline(always)]
    pub fn is_low(&self) -> bool {
        *self == SignalAssert::Low
    }
}
#[doc = "Field `rts_value` writer - Value to override Request-to-Send signal if override is enabled"]
pub type RtsValueW<'a, REG> = crate::BitWriter<'a, REG, SignalAssert>;
impl<'a, REG> RtsValueW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Assert this signal"]
    #[inline(always)]
    pub fn high(self) -> &'a mut crate::W<REG> {
        self.variant(SignalAssert::High)
    }
    #[doc = "Deassert this signal"]
    #[inline(always)]
    pub fn low(self) -> &'a mut crate::W<REG> {
        self.variant(SignalAssert::Low)
    }
}
impl R {
    #[doc = "Bit 0 - Enable manual override of transmit signal"]
    #[inline(always)]
    pub fn transmit_signal(&self) -> TransmitSignalR {
        TransmitSignalR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Value to override transmit signal if override is enabled"]
    #[inline(always)]
    pub fn transmit_value(&self) -> TransmitValueR {
        TransmitValueR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Enable manual override of Request-to-Send flow control signal"]
    #[inline(always)]
    pub fn rts_signal(&self) -> RtsSignalR {
        RtsSignalR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Value to override Request-to-Send signal if override is enabled"]
    #[inline(always)]
    pub fn rts_value(&self) -> RtsValueR {
        RtsValueR::new(((self.bits >> 3) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Enable manual override of transmit signal"]
    #[inline(always)]
    pub fn transmit_signal(&mut self) -> TransmitSignalW<'_, SignalOverrideSpec> {
        TransmitSignalW::new(self, 0)
    }
    #[doc = "Bit 1 - Value to override transmit signal if override is enabled"]
    #[inline(always)]
    pub fn transmit_value(&mut self) -> TransmitValueW<'_, SignalOverrideSpec> {
        TransmitValueW::new(self, 1)
    }
    #[doc = "Bit 2 - Enable manual override of Request-to-Send flow control signal"]
    #[inline(always)]
    pub fn rts_signal(&mut self) -> RtsSignalW<'_, SignalOverrideSpec> {
        RtsSignalW::new(self, 2)
    }
    #[doc = "Bit 3 - Value to override Request-to-Send signal if override is enabled"]
    #[inline(always)]
    pub fn rts_value(&mut self) -> RtsValueW<'_, SignalOverrideSpec> {
        RtsValueW::new(self, 3)
    }
}
#[doc = "Manual override of flow control signal\n\nYou can [`read`](crate::Reg::read) this register and get [`signal_override::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`signal_override::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SignalOverrideSpec;
impl crate::RegisterSpec for SignalOverrideSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`signal_override::R`](R) reader structure"]
impl crate::Readable for SignalOverrideSpec {}
#[doc = "`write(|w| ..)` method takes [`signal_override::W`](W) writer structure"]
impl crate::Writable for SignalOverrideSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets signal_override to value 0"]
impl crate::Resettable for SignalOverrideSpec {}
