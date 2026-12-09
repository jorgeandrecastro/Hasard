#[doc = "Register `timer_tcr1` reader"]
pub type R = crate::R<TimerTcr1Spec>;
#[doc = "Register `timer_tcr1` writer"]
pub type W = crate::W<TimerTcr1Spec>;
#[doc = "Field `timer_tcr1_cnt` reader - "]
pub type TimerTcr1CntR = crate::FieldReader<u32>;
#[doc = "Field `timer_tcr1_cnt` writer - "]
pub type TimerTcr1CntW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31"]
    #[inline(always)]
    pub fn timer_tcr1_cnt(&self) -> TimerTcr1CntR {
        TimerTcr1CntR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31"]
    #[inline(always)]
    pub fn timer_tcr1_cnt(&mut self) -> TimerTcr1CntW<'_, TimerTcr1Spec> {
        TimerTcr1CntW::new(self, 0)
    }
}
#[doc = "timer_tcr1 (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`timer_tcr1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer_tcr1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TimerTcr1Spec;
impl crate::RegisterSpec for TimerTcr1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`timer_tcr1::R`](R) reader structure"]
impl crate::Readable for TimerTcr1Spec {}
#[doc = "`write(|w| ..)` method takes [`timer_tcr1::W`](W) writer structure"]
impl crate::Writable for TimerTcr1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets timer_tcr1 to value 0"]
impl crate::Resettable for TimerTcr1Spec {}
