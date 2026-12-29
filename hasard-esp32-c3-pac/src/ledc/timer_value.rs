#[doc = "Register `TIMER%s_VALUE` reader"]
pub type R = crate::R<TimerValueSpec>;
#[doc = "Field `CNT` reader - reg_lstimer0_cnt."]
pub type CntR = crate::FieldReader<u16>;
impl R {
    #[doc = "Bits 0:13 - reg_lstimer0_cnt."]
    #[inline(always)]
    pub fn cnt(&self) -> CntR {
        CntR::new((self.bits & 0x3fff) as u16)
    }
}
#[doc = "LEDC_LSTIMER%s_VALUE.\n\nYou can [`read`](crate::Reg::read) this register and get [`timer_value::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TimerValueSpec;
impl crate::RegisterSpec for TimerValueSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`timer_value::R`](R) reader structure"]
impl crate::Readable for TimerValueSpec {}
#[doc = "`reset()` method sets TIMER%s_VALUE to value 0"]
impl crate::Resettable for TimerValueSpec {}
