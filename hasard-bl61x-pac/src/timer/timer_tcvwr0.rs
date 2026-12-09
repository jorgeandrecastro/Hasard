#[doc = "Register `timer_tcvwr0` reader"]
pub type R = crate::R<TimerTcvwr0Spec>;
#[doc = "Register `timer_tcvwr0` writer"]
pub type W = crate::W<TimerTcvwr0Spec>;
#[doc = "Field `timer_tcr0_cnt_lat` reader - "]
pub type TimerTcr0CntLatR = crate::FieldReader<u32>;
#[doc = "Field `timer_tcr0_cnt_lat` writer - "]
pub type TimerTcr0CntLatW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31"]
    #[inline(always)]
    pub fn timer_tcr0_cnt_lat(&self) -> TimerTcr0CntLatR {
        TimerTcr0CntLatR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31"]
    #[inline(always)]
    pub fn timer_tcr0_cnt_lat(&mut self) -> TimerTcr0CntLatW<'_, TimerTcvwr0Spec> {
        TimerTcr0CntLatW::new(self, 0)
    }
}
#[doc = "timer_tcvwr0 (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`timer_tcvwr0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer_tcvwr0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TimerTcvwr0Spec;
impl crate::RegisterSpec for TimerTcvwr0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`timer_tcvwr0::R`](R) reader structure"]
impl crate::Readable for TimerTcvwr0Spec {}
#[doc = "`write(|w| ..)` method takes [`timer_tcvwr0::W`](W) writer structure"]
impl crate::Writable for TimerTcvwr0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets timer_tcvwr0 to value 0"]
impl crate::Resettable for TimerTcvwr0Spec {}
