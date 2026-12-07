#[doc = "Register `timer_tcvsyn1` reader"]
pub type R = crate::R<TimerTcvsyn1Spec>;
#[doc = "Register `timer_tcvsyn1` writer"]
pub type W = crate::W<TimerTcvsyn1Spec>;
#[doc = "Field `timer_tcr1_cnt_sync` reader - "]
pub type TimerTcr1CntSyncR = crate::FieldReader<u32>;
#[doc = "Field `timer_tcr1_cnt_sync` writer - "]
pub type TimerTcr1CntSyncW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31"]
    #[inline(always)]
    pub fn timer_tcr1_cnt_sync(&self) -> TimerTcr1CntSyncR {
        TimerTcr1CntSyncR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31"]
    #[inline(always)]
    pub fn timer_tcr1_cnt_sync(&mut self) -> TimerTcr1CntSyncW<'_, TimerTcvsyn1Spec> {
        TimerTcr1CntSyncW::new(self, 0)
    }
}
#[doc = "timer_tcvsyn1 (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`timer_tcvsyn1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer_tcvsyn1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TimerTcvsyn1Spec;
impl crate::RegisterSpec for TimerTcvsyn1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`timer_tcvsyn1::R`](R) reader structure"]
impl crate::Readable for TimerTcvsyn1Spec {}
#[doc = "`write(|w| ..)` method takes [`timer_tcvsyn1::W`](W) writer structure"]
impl crate::Writable for TimerTcvsyn1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets timer_tcvsyn1 to value 0"]
impl crate::Resettable for TimerTcvsyn1Spec {}
