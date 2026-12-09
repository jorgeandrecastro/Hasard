#[doc = "Register `timer_tcmr` reader"]
pub type R = crate::R<TimerTcmrSpec>;
#[doc = "Register `timer_tcmr` writer"]
pub type W = crate::W<TimerTcmrSpec>;
#[doc = "Field `timer0_mode` reader - "]
pub type Timer0ModeR = crate::BitReader;
#[doc = "Field `timer0_mode` writer - "]
pub type Timer0ModeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `timer1_mode` reader - "]
pub type Timer1ModeR = crate::BitReader;
#[doc = "Field `timer1_mode` writer - "]
pub type Timer1ModeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `timer0_align` reader - "]
pub type Timer0AlignR = crate::BitReader;
#[doc = "Field `timer0_align` writer - "]
pub type Timer0AlignW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `timer1_align` reader - "]
pub type Timer1AlignR = crate::BitReader;
#[doc = "Field `timer1_align` writer - "]
pub type Timer1AlignW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn timer0_mode(&self) -> Timer0ModeR {
        Timer0ModeR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn timer1_mode(&self) -> Timer1ModeR {
        Timer1ModeR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn timer0_align(&self) -> Timer0AlignR {
        Timer0AlignR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn timer1_align(&self) -> Timer1AlignR {
        Timer1AlignR::new(((self.bits >> 6) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn timer0_mode(&mut self) -> Timer0ModeW<'_, TimerTcmrSpec> {
        Timer0ModeW::new(self, 1)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn timer1_mode(&mut self) -> Timer1ModeW<'_, TimerTcmrSpec> {
        Timer1ModeW::new(self, 2)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn timer0_align(&mut self) -> Timer0AlignW<'_, TimerTcmrSpec> {
        Timer0AlignW::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn timer1_align(&mut self) -> Timer1AlignW<'_, TimerTcmrSpec> {
        Timer1AlignW::new(self, 6)
    }
}
#[doc = "timer_tcmr (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`timer_tcmr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer_tcmr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TimerTcmrSpec;
impl crate::RegisterSpec for TimerTcmrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`timer_tcmr::R`](R) reader structure"]
impl crate::Readable for TimerTcmrSpec {}
#[doc = "`write(|w| ..)` method takes [`timer_tcmr::W`](W) writer structure"]
impl crate::Writable for TimerTcmrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets timer_tcmr to value 0"]
impl crate::Resettable for TimerTcmrSpec {}
