#[doc = "Register `DIAG0` reader"]
pub type R = crate::R<Diag0Spec>;
#[doc = "Field `LOW_POWER_DIAG1` reader - "]
pub type LowPowerDiag1R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31"]
    #[inline(always)]
    pub fn low_power_diag1(&self) -> LowPowerDiag1R {
        LowPowerDiag1R::new(self.bits)
    }
}
#[doc = "rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`diag0::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Diag0Spec;
impl crate::RegisterSpec for Diag0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`diag0::R`](R) reader structure"]
impl crate::Readable for Diag0Spec {}
#[doc = "`reset()` method sets DIAG0 to value 0"]
impl crate::Resettable for Diag0Spec {}
