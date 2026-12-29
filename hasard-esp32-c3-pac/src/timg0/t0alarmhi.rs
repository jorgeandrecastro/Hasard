#[doc = "Register `T0ALARMHI` reader"]
pub type R = crate::R<T0alarmhiSpec>;
#[doc = "Register `T0ALARMHI` writer"]
pub type W = crate::W<T0alarmhiSpec>;
#[doc = "Field `ALARM_HI` reader - reg_t0_alarm_hi."]
pub type AlarmHiR = crate::FieldReader<u32>;
#[doc = "Field `ALARM_HI` writer - reg_t0_alarm_hi."]
pub type AlarmHiW<'a, REG> = crate::FieldWriter<'a, REG, 22, u32>;
impl R {
    #[doc = "Bits 0:21 - reg_t0_alarm_hi."]
    #[inline(always)]
    pub fn alarm_hi(&self) -> AlarmHiR {
        AlarmHiR::new(self.bits & 0x003f_ffff)
    }
}
impl W {
    #[doc = "Bits 0:21 - reg_t0_alarm_hi."]
    #[inline(always)]
    pub fn alarm_hi(&mut self) -> AlarmHiW<'_, T0alarmhiSpec> {
        AlarmHiW::new(self, 0)
    }
}
#[doc = "TIMG_T0ALARMHI_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`t0alarmhi::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`t0alarmhi::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct T0alarmhiSpec;
impl crate::RegisterSpec for T0alarmhiSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`t0alarmhi::R`](R) reader structure"]
impl crate::Readable for T0alarmhiSpec {}
#[doc = "`write(|w| ..)` method takes [`t0alarmhi::W`](W) writer structure"]
impl crate::Writable for T0alarmhiSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets T0ALARMHI to value 0"]
impl crate::Resettable for T0alarmhiSpec {}
