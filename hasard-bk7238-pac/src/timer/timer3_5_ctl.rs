#[doc = "Register `timer3_5_ctl` reader"]
pub type R = crate::R<Timer3_5CtlSpec>;
#[doc = "Register `timer3_5_ctl` writer"]
pub type W = crate::W<Timer3_5CtlSpec>;
#[doc = "Field `timerctl3_en_bit` reader - "]
pub type Timerctl3EnBitR = crate::BitReader;
#[doc = "Field `timerctl3_en_bit` writer - "]
pub type Timerctl3EnBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `timerctl4_en_bit` reader - "]
pub type Timerctl4EnBitR = crate::BitReader;
#[doc = "Field `timerctl4_en_bit` writer - "]
pub type Timerctl4EnBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `timerctl5_en_bit` reader - "]
pub type Timerctl5EnBitR = crate::BitReader;
#[doc = "Field `timerctl5_en_bit` writer - "]
pub type Timerctl5EnBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `timerctlb_clkdiv` reader - "]
pub type TimerctlbClkdivR = crate::FieldReader;
#[doc = "Field `timerctlb_clkdiv` writer - "]
pub type TimerctlbClkdivW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `timerctl3_int_bit` reader - "]
pub type Timerctl3IntBitR = crate::BitReader;
#[doc = "Field `timerctl3_int_bit` writer - "]
pub type Timerctl3IntBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `timerctl4_int_bit` reader - "]
pub type Timerctl4IntBitR = crate::BitReader;
#[doc = "Field `timerctl4_int_bit` writer - "]
pub type Timerctl4IntBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `timerctl5_int_bit` reader - "]
pub type Timerctl5IntBitR = crate::BitReader;
#[doc = "Field `timerctl5_int_bit` writer - "]
pub type Timerctl5IntBitW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn timerctl3_en_bit(&self) -> Timerctl3EnBitR {
        Timerctl3EnBitR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn timerctl4_en_bit(&self) -> Timerctl4EnBitR {
        Timerctl4EnBitR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn timerctl5_en_bit(&self) -> Timerctl5EnBitR {
        Timerctl5EnBitR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bits 3:5"]
    #[inline(always)]
    pub fn timerctlb_clkdiv(&self) -> TimerctlbClkdivR {
        TimerctlbClkdivR::new(((self.bits >> 3) & 7) as u8)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn timerctl3_int_bit(&self) -> Timerctl3IntBitR {
        Timerctl3IntBitR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn timerctl4_int_bit(&self) -> Timerctl4IntBitR {
        Timerctl4IntBitR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn timerctl5_int_bit(&self) -> Timerctl5IntBitR {
        Timerctl5IntBitR::new(((self.bits >> 9) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn timerctl3_en_bit(&mut self) -> Timerctl3EnBitW<'_, Timer3_5CtlSpec> {
        Timerctl3EnBitW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn timerctl4_en_bit(&mut self) -> Timerctl4EnBitW<'_, Timer3_5CtlSpec> {
        Timerctl4EnBitW::new(self, 1)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn timerctl5_en_bit(&mut self) -> Timerctl5EnBitW<'_, Timer3_5CtlSpec> {
        Timerctl5EnBitW::new(self, 2)
    }
    #[doc = "Bits 3:5"]
    #[inline(always)]
    pub fn timerctlb_clkdiv(&mut self) -> TimerctlbClkdivW<'_, Timer3_5CtlSpec> {
        TimerctlbClkdivW::new(self, 3)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn timerctl3_int_bit(&mut self) -> Timerctl3IntBitW<'_, Timer3_5CtlSpec> {
        Timerctl3IntBitW::new(self, 7)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn timerctl4_int_bit(&mut self) -> Timerctl4IntBitW<'_, Timer3_5CtlSpec> {
        Timerctl4IntBitW::new(self, 8)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn timerctl5_int_bit(&mut self) -> Timerctl5IntBitW<'_, Timer3_5CtlSpec> {
        Timerctl5IntBitW::new(self, 9)
    }
}
#[doc = "timer3_5_ctl register\n\nYou can [`read`](crate::Reg::read) this register and get [`timer3_5_ctl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer3_5_ctl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Timer3_5CtlSpec;
impl crate::RegisterSpec for Timer3_5CtlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`timer3_5_ctl::R`](R) reader structure"]
impl crate::Readable for Timer3_5CtlSpec {}
#[doc = "`write(|w| ..)` method takes [`timer3_5_ctl::W`](W) writer structure"]
impl crate::Writable for Timer3_5CtlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets timer3_5_ctl to value 0"]
impl crate::Resettable for Timer3_5CtlSpec {}
