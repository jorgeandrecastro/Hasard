#[doc = "Register `bus_busy` reader"]
pub type R = crate::R<BusBusySpec>;
#[doc = "Register `bus_busy` writer"]
pub type W = crate::W<BusBusySpec>;
#[doc = "Indicator to I2C bus busy signal\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Busy {
    #[doc = "1: Bus is busy"]
    Busy = 1,
    #[doc = "0: Bus is not busy"]
    Idle = 0,
}
impl From<Busy> for bool {
    #[inline(always)]
    fn from(variant: Busy) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `busy` reader - Indicator to I2C bus busy signal"]
pub type BusyR = crate::BitReader<Busy>;
impl BusyR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Busy {
        match self.bits {
            true => Busy::Busy,
            false => Busy::Idle,
        }
    }
    #[doc = "Bus is busy"]
    #[inline(always)]
    pub fn is_busy(&self) -> bool {
        *self == Busy::Busy
    }
    #[doc = "Bus is not busy"]
    #[inline(always)]
    pub fn is_idle(&self) -> bool {
        *self == Busy::Idle
    }
}
#[doc = "Force clear I2C bus busy state\n\n Not for normal use; only use when I2C bus hangs\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ForceClear {
    #[doc = "1: Write 1 to force clear busy flag"]
    Clear = 1,
}
impl From<ForceClear> for bool {
    #[inline(always)]
    fn from(variant: ForceClear) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `force_clear` writer - Force clear I2C bus busy state\n\n Not for normal use; only use when I2C bus hangs"]
pub type ForceClearW<'a, REG> = crate::BitWriter<'a, REG, ForceClear>;
impl<'a, REG> ForceClearW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Write 1 to force clear busy flag"]
    #[inline(always)]
    pub fn clear(self) -> &'a mut crate::W<REG> {
        self.variant(ForceClear::Clear)
    }
}
impl R {
    #[doc = "Bit 0 - Indicator to I2C bus busy signal"]
    #[inline(always)]
    pub fn busy(&self) -> BusyR {
        BusyR::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 1 - Force clear I2C bus busy state\n\n Not for normal use; only use when I2C bus hangs"]
    #[inline(always)]
    pub fn force_clear(&mut self) -> ForceClearW<'_, BusBusySpec> {
        ForceClearW::new(self, 1)
    }
}
#[doc = "Bus busy state indicator\n\nYou can [`read`](crate::Reg::read) this register and get [`bus_busy::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bus_busy::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct BusBusySpec;
impl crate::RegisterSpec for BusBusySpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`bus_busy::R`](R) reader structure"]
impl crate::Readable for BusBusySpec {}
#[doc = "`write(|w| ..)` method takes [`bus_busy::W`](W) writer structure"]
impl crate::Writable for BusBusySpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets bus_busy to value 0"]
impl crate::Resettable for BusBusySpec {}
