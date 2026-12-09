#[doc = "Register `timer_tcer` reader"]
pub type R = crate::R<TimerTcerSpec>;
#[doc = "Register `timer_tcer` writer"]
pub type W = crate::W<TimerTcerSpec>;
#[doc = "Field `timer0_en` reader - "]
pub type Timer0EnR = crate::BitReader;
#[doc = "Field `timer0_en` writer - "]
pub type Timer0EnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `timer1_en` reader - "]
pub type Timer1EnR = crate::BitReader;
#[doc = "Field `timer1_en` writer - "]
pub type Timer1EnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `timer_tcr0_cnt_clr` reader - "]
pub type TimerTcr0CntClrR = crate::BitReader;
#[doc = "Field `timer_tcr0_cnt_clr` writer - "]
pub type TimerTcr0CntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `timer_tcr1_cnt_clr` reader - "]
pub type TimerTcr1CntClrR = crate::BitReader;
#[doc = "Field `timer_tcr1_cnt_clr` writer - "]
pub type TimerTcr1CntClrW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn timer0_en(&self) -> Timer0EnR {
        Timer0EnR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn timer1_en(&self) -> Timer1EnR {
        Timer1EnR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn timer_tcr0_cnt_clr(&self) -> TimerTcr0CntClrR {
        TimerTcr0CntClrR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn timer_tcr1_cnt_clr(&self) -> TimerTcr1CntClrR {
        TimerTcr1CntClrR::new(((self.bits >> 6) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn timer0_en(&mut self) -> Timer0EnW<'_, TimerTcerSpec> {
        Timer0EnW::new(self, 1)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn timer1_en(&mut self) -> Timer1EnW<'_, TimerTcerSpec> {
        Timer1EnW::new(self, 2)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn timer_tcr0_cnt_clr(&mut self) -> TimerTcr0CntClrW<'_, TimerTcerSpec> {
        TimerTcr0CntClrW::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn timer_tcr1_cnt_clr(&mut self) -> TimerTcr1CntClrW<'_, TimerTcerSpec> {
        TimerTcr1CntClrW::new(self, 6)
    }
}
#[doc = "timer_tcer (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`timer_tcer::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer_tcer::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TimerTcerSpec;
impl crate::RegisterSpec for TimerTcerSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`timer_tcer::R`](R) reader structure"]
impl crate::Readable for TimerTcerSpec {}
#[doc = "`write(|w| ..)` method takes [`timer_tcer::W`](W) writer structure"]
impl crate::Writable for TimerTcerSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets timer_tcer to value 0"]
impl crate::Resettable for TimerTcerSpec {}
