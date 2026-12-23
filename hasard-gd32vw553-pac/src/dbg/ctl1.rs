#[doc = "Register `ctl1` reader"]
pub type R = crate::R<Ctl1Spec>;
#[doc = "Register `ctl1` writer"]
pub type W = crate::W<Ctl1Spec>;
#[doc = "Field `timer1_hold` reader - < hold TIMER1 counter when core is halted"]
pub type Timer1HoldR = crate::BitReader;
#[doc = "Field `timer1_hold` writer - < hold TIMER1 counter when core is halted"]
pub type Timer1HoldW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `timer2_hold` reader - < hold TIMER2 counter when core is halted"]
pub type Timer2HoldR = crate::BitReader;
#[doc = "Field `timer2_hold` writer - < hold TIMER2 counter when core is halted"]
pub type Timer2HoldW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `timer5_hold` reader - < hold TIMER5 counter when core is halted"]
pub type Timer5HoldR = crate::BitReader;
#[doc = "Field `timer5_hold` writer - < hold TIMER5 counter when core is halted"]
pub type Timer5HoldW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `rtc_hold` reader - < hold RTC calendar and wakeup counter when core is halted"]
pub type RtcHoldR = crate::BitReader;
#[doc = "Field `rtc_hold` writer - < hold RTC calendar and wakeup counter when core is halted"]
pub type RtcHoldW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `wwdgt_hold` reader - < debug WWDGT kept when core is halted"]
pub type WwdgtHoldR = crate::BitReader;
#[doc = "Field `wwdgt_hold` writer - < debug WWDGT kept when core is halted"]
pub type WwdgtHoldW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `fwdgt_hold` reader - < debug FWDGT kept when core is halted"]
pub type FwdgtHoldR = crate::BitReader;
#[doc = "Field `fwdgt_hold` writer - < debug FWDGT kept when core is halted"]
pub type FwdgtHoldW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `i2c0_hold` reader - < hold I2C0 smbus when core is halted"]
pub type I2c0HoldR = crate::BitReader;
#[doc = "Field `i2c0_hold` writer - < hold I2C0 smbus when core is halted"]
pub type I2c0HoldW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `i2c1_hold` reader - < hold I2C1 smbus when core is halted"]
pub type I2c1HoldR = crate::BitReader;
#[doc = "Field `i2c1_hold` writer - < hold I2C1 smbus when core is halted"]
pub type I2c1HoldW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - < hold TIMER1 counter when core is halted"]
    #[inline(always)]
    pub fn timer1_hold(&self) -> Timer1HoldR {
        Timer1HoldR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - < hold TIMER2 counter when core is halted"]
    #[inline(always)]
    pub fn timer2_hold(&self) -> Timer2HoldR {
        Timer2HoldR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 4 - < hold TIMER5 counter when core is halted"]
    #[inline(always)]
    pub fn timer5_hold(&self) -> Timer5HoldR {
        Timer5HoldR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 10 - < hold RTC calendar and wakeup counter when core is halted"]
    #[inline(always)]
    pub fn rtc_hold(&self) -> RtcHoldR {
        RtcHoldR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - < debug WWDGT kept when core is halted"]
    #[inline(always)]
    pub fn wwdgt_hold(&self) -> WwdgtHoldR {
        WwdgtHoldR::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - < debug FWDGT kept when core is halted"]
    #[inline(always)]
    pub fn fwdgt_hold(&self) -> FwdgtHoldR {
        FwdgtHoldR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 21 - < hold I2C0 smbus when core is halted"]
    #[inline(always)]
    pub fn i2c0_hold(&self) -> I2c0HoldR {
        I2c0HoldR::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - < hold I2C1 smbus when core is halted"]
    #[inline(always)]
    pub fn i2c1_hold(&self) -> I2c1HoldR {
        I2c1HoldR::new(((self.bits >> 22) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - < hold TIMER1 counter when core is halted"]
    #[inline(always)]
    pub fn timer1_hold(&mut self) -> Timer1HoldW<'_, Ctl1Spec> {
        Timer1HoldW::new(self, 0)
    }
    #[doc = "Bit 1 - < hold TIMER2 counter when core is halted"]
    #[inline(always)]
    pub fn timer2_hold(&mut self) -> Timer2HoldW<'_, Ctl1Spec> {
        Timer2HoldW::new(self, 1)
    }
    #[doc = "Bit 4 - < hold TIMER5 counter when core is halted"]
    #[inline(always)]
    pub fn timer5_hold(&mut self) -> Timer5HoldW<'_, Ctl1Spec> {
        Timer5HoldW::new(self, 4)
    }
    #[doc = "Bit 10 - < hold RTC calendar and wakeup counter when core is halted"]
    #[inline(always)]
    pub fn rtc_hold(&mut self) -> RtcHoldW<'_, Ctl1Spec> {
        RtcHoldW::new(self, 10)
    }
    #[doc = "Bit 11 - < debug WWDGT kept when core is halted"]
    #[inline(always)]
    pub fn wwdgt_hold(&mut self) -> WwdgtHoldW<'_, Ctl1Spec> {
        WwdgtHoldW::new(self, 11)
    }
    #[doc = "Bit 12 - < debug FWDGT kept when core is halted"]
    #[inline(always)]
    pub fn fwdgt_hold(&mut self) -> FwdgtHoldW<'_, Ctl1Spec> {
        FwdgtHoldW::new(self, 12)
    }
    #[doc = "Bit 21 - < hold I2C0 smbus when core is halted"]
    #[inline(always)]
    pub fn i2c0_hold(&mut self) -> I2c0HoldW<'_, Ctl1Spec> {
        I2c0HoldW::new(self, 21)
    }
    #[doc = "Bit 22 - < hold I2C1 smbus when core is halted"]
    #[inline(always)]
    pub fn i2c1_hold(&mut self) -> I2c1HoldW<'_, Ctl1Spec> {
        I2c1HoldW::new(self, 22)
    }
}
#[doc = "< DBG control register 1\n\nYou can [`read`](crate::Reg::read) this register and get [`ctl1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctl1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ctl1Spec;
impl crate::RegisterSpec for Ctl1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ctl1::R`](R) reader structure"]
impl crate::Readable for Ctl1Spec {}
#[doc = "`write(|w| ..)` method takes [`ctl1::W`](W) writer structure"]
impl crate::Writable for Ctl1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ctl1 to value 0"]
impl crate::Resettable for Ctl1Spec {}
