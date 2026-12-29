#[doc = "Register `CH%s_DUTY_R` reader"]
pub type R = crate::R<ChDutyRSpec>;
#[doc = "Field `DUTY_R` reader - reg_duty_lsch0_r."]
pub type DutyRR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:18 - reg_duty_lsch0_r."]
    #[inline(always)]
    pub fn duty_r(&self) -> DutyRR {
        DutyRR::new(self.bits & 0x0007_ffff)
    }
}
#[doc = "LEDC_LSCH%s_DUTY_R.\n\nYou can [`read`](crate::Reg::read) this register and get [`ch_duty_r::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ChDutyRSpec;
impl crate::RegisterSpec for ChDutyRSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ch_duty_r::R`](R) reader structure"]
impl crate::Readable for ChDutyRSpec {}
#[doc = "`reset()` method sets CH%s_DUTY_R to value 0"]
impl crate::Resettable for ChDutyRSpec {}
