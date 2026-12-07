#[doc = "Register `timer_tcvwr1` reader"]
pub type R = crate::R<TimerTcvwr1Spec>;
#[doc = "Register `timer_tcvwr1` writer"]
pub type W = crate::W<TimerTcvwr1Spec>;
#[doc = "Field `timer_tcr1_cnt_lat` reader - "]
pub type TimerTcr1CntLatR = crate::FieldReader<u32>;
#[doc = "Field `timer_tcr1_cnt_lat` writer - "]
pub type TimerTcr1CntLatW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31"]
    #[inline(always)]
    pub fn timer_tcr1_cnt_lat(&self) -> TimerTcr1CntLatR {
        TimerTcr1CntLatR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31"]
    #[inline(always)]
    pub fn timer_tcr1_cnt_lat(&mut self) -> TimerTcr1CntLatW<'_, TimerTcvwr1Spec> {
        TimerTcr1CntLatW::new(self, 0)
    }
}
#[doc = "timer_tcvwr1 (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`timer_tcvwr1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer_tcvwr1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TimerTcvwr1Spec;
impl crate::RegisterSpec for TimerTcvwr1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`timer_tcvwr1::R`](R) reader structure"]
impl crate::Readable for TimerTcvwr1Spec {}
#[doc = "`write(|w| ..)` method takes [`timer_tcvwr1::W`](W) writer structure"]
impl crate::Writable for TimerTcvwr1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets timer_tcvwr1 to value 0"]
impl crate::Resettable for TimerTcvwr1Spec {}
