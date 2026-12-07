#[doc = "Register `timer_tcr0` reader"]
pub type R = crate::R<TimerTcr0Spec>;
#[doc = "Register `timer_tcr0` writer"]
pub type W = crate::W<TimerTcr0Spec>;
#[doc = "Field `timer_tcr0_cnt` reader - "]
pub type TimerTcr0CntR = crate::FieldReader<u32>;
#[doc = "Field `timer_tcr0_cnt` writer - "]
pub type TimerTcr0CntW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31"]
    #[inline(always)]
    pub fn timer_tcr0_cnt(&self) -> TimerTcr0CntR {
        TimerTcr0CntR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31"]
    #[inline(always)]
    pub fn timer_tcr0_cnt(&mut self) -> TimerTcr0CntW<'_, TimerTcr0Spec> {
        TimerTcr0CntW::new(self, 0)
    }
}
#[doc = "timer_tcr0 (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`timer_tcr0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer_tcr0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TimerTcr0Spec;
impl crate::RegisterSpec for TimerTcr0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`timer_tcr0::R`](R) reader structure"]
impl crate::Readable for TimerTcr0Spec {}
#[doc = "`write(|w| ..)` method takes [`timer_tcr0::W`](W) writer structure"]
impl crate::Writable for TimerTcr0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets timer_tcr0 to value 0"]
impl crate::Resettable for TimerTcr0Spec {}
