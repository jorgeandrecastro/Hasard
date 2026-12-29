#[doc = "Register `T0ALARMLO` reader"]
pub type R = crate::R<T0alarmloSpec>;
#[doc = "Register `T0ALARMLO` writer"]
pub type W = crate::W<T0alarmloSpec>;
#[doc = "Field `ALARM_LO` reader - reg_t0_alarm_lo."]
pub type AlarmLoR = crate::FieldReader<u32>;
#[doc = "Field `ALARM_LO` writer - reg_t0_alarm_lo."]
pub type AlarmLoW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - reg_t0_alarm_lo."]
    #[inline(always)]
    pub fn alarm_lo(&self) -> AlarmLoR {
        AlarmLoR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - reg_t0_alarm_lo."]
    #[inline(always)]
    pub fn alarm_lo(&mut self) -> AlarmLoW<'_, T0alarmloSpec> {
        AlarmLoW::new(self, 0)
    }
}
#[doc = "TIMG_T0ALARMLO_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`t0alarmlo::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`t0alarmlo::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct T0alarmloSpec;
impl crate::RegisterSpec for T0alarmloSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`t0alarmlo::R`](R) reader structure"]
impl crate::Readable for T0alarmloSpec {}
#[doc = "`write(|w| ..)` method takes [`t0alarmlo::W`](W) writer structure"]
impl crate::Writable for T0alarmloSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets T0ALARMLO to value 0"]
impl crate::Resettable for T0alarmloSpec {}
