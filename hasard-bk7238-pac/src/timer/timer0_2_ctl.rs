#[doc = "Register `timer0_2_ctl` reader"]
pub type R = crate::R<Timer0_2CtlSpec>;
#[doc = "Register `timer0_2_ctl` writer"]
pub type W = crate::W<Timer0_2CtlSpec>;
#[doc = "Field `timerctl0_en_bit` reader - "]
pub type Timerctl0EnBitR = crate::BitReader;
#[doc = "Field `timerctl0_en_bit` writer - "]
pub type Timerctl0EnBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `timerctl1_en_bit` reader - "]
pub type Timerctl1EnBitR = crate::BitReader;
#[doc = "Field `timerctl1_en_bit` writer - "]
pub type Timerctl1EnBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `timerctl2_en_bit` reader - "]
pub type Timerctl2EnBitR = crate::BitReader;
#[doc = "Field `timerctl2_en_bit` writer - "]
pub type Timerctl2EnBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `timerctla_clkdiv` reader - "]
pub type TimerctlaClkdivR = crate::FieldReader;
#[doc = "Field `timerctla_clkdiv` writer - "]
pub type TimerctlaClkdivW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `timerctl0_int_bit` reader - "]
pub type Timerctl0IntBitR = crate::BitReader;
#[doc = "Field `timerctl0_int_bit` writer - "]
pub type Timerctl0IntBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `timerctl1_int_bit` reader - "]
pub type Timerctl1IntBitR = crate::BitReader;
#[doc = "Field `timerctl1_int_bit` writer - "]
pub type Timerctl1IntBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `timerctl2_int_bit` reader - "]
pub type Timerctl2IntBitR = crate::BitReader;
#[doc = "Field `timerctl2_int_bit` writer - "]
pub type Timerctl2IntBitW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn timerctl0_en_bit(&self) -> Timerctl0EnBitR {
        Timerctl0EnBitR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn timerctl1_en_bit(&self) -> Timerctl1EnBitR {
        Timerctl1EnBitR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn timerctl2_en_bit(&self) -> Timerctl2EnBitR {
        Timerctl2EnBitR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bits 3:5"]
    #[inline(always)]
    pub fn timerctla_clkdiv(&self) -> TimerctlaClkdivR {
        TimerctlaClkdivR::new(((self.bits >> 3) & 7) as u8)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn timerctl0_int_bit(&self) -> Timerctl0IntBitR {
        Timerctl0IntBitR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn timerctl1_int_bit(&self) -> Timerctl1IntBitR {
        Timerctl1IntBitR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn timerctl2_int_bit(&self) -> Timerctl2IntBitR {
        Timerctl2IntBitR::new(((self.bits >> 9) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn timerctl0_en_bit(&mut self) -> Timerctl0EnBitW<'_, Timer0_2CtlSpec> {
        Timerctl0EnBitW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn timerctl1_en_bit(&mut self) -> Timerctl1EnBitW<'_, Timer0_2CtlSpec> {
        Timerctl1EnBitW::new(self, 1)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn timerctl2_en_bit(&mut self) -> Timerctl2EnBitW<'_, Timer0_2CtlSpec> {
        Timerctl2EnBitW::new(self, 2)
    }
    #[doc = "Bits 3:5"]
    #[inline(always)]
    pub fn timerctla_clkdiv(&mut self) -> TimerctlaClkdivW<'_, Timer0_2CtlSpec> {
        TimerctlaClkdivW::new(self, 3)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn timerctl0_int_bit(&mut self) -> Timerctl0IntBitW<'_, Timer0_2CtlSpec> {
        Timerctl0IntBitW::new(self, 7)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn timerctl1_int_bit(&mut self) -> Timerctl1IntBitW<'_, Timer0_2CtlSpec> {
        Timerctl1IntBitW::new(self, 8)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn timerctl2_int_bit(&mut self) -> Timerctl2IntBitW<'_, Timer0_2CtlSpec> {
        Timerctl2IntBitW::new(self, 9)
    }
}
#[doc = "timer0_2_ctl register\n\nYou can [`read`](crate::Reg::read) this register and get [`timer0_2_ctl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer0_2_ctl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Timer0_2CtlSpec;
impl crate::RegisterSpec for Timer0_2CtlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`timer0_2_ctl::R`](R) reader structure"]
impl crate::Readable for Timer0_2CtlSpec {}
#[doc = "`write(|w| ..)` method takes [`timer0_2_ctl::W`](W) writer structure"]
impl crate::Writable for Timer0_2CtlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets timer0_2_ctl to value 0"]
impl crate::Resettable for Timer0_2CtlSpec {}
