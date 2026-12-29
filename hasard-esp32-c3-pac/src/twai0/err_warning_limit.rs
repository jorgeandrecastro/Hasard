#[doc = "Register `ERR_WARNING_LIMIT` reader"]
pub type R = crate::R<ErrWarningLimitSpec>;
#[doc = "Register `ERR_WARNING_LIMIT` writer"]
pub type W = crate::W<ErrWarningLimitSpec>;
#[doc = "Field `ERR_WARNING_LIMIT` reader - Error warning threshold. In the case when any of a error counter value exceeds the threshold, or all the error counter values are below the threshold, an error warning interrupt will be triggered (given the enable signal is valid)."]
pub type ErrWarningLimitR = crate::FieldReader;
#[doc = "Field `ERR_WARNING_LIMIT` writer - Error warning threshold. In the case when any of a error counter value exceeds the threshold, or all the error counter values are below the threshold, an error warning interrupt will be triggered (given the enable signal is valid)."]
pub type ErrWarningLimitW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
impl R {
    #[doc = "Bits 0:7 - Error warning threshold. In the case when any of a error counter value exceeds the threshold, or all the error counter values are below the threshold, an error warning interrupt will be triggered (given the enable signal is valid)."]
    #[inline(always)]
    pub fn err_warning_limit(&self) -> ErrWarningLimitR {
        ErrWarningLimitR::new((self.bits & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7 - Error warning threshold. In the case when any of a error counter value exceeds the threshold, or all the error counter values are below the threshold, an error warning interrupt will be triggered (given the enable signal is valid)."]
    #[inline(always)]
    pub fn err_warning_limit(&mut self) -> ErrWarningLimitW<'_, ErrWarningLimitSpec> {
        ErrWarningLimitW::new(self, 0)
    }
}
#[doc = "Error Warning Limit Register\n\nYou can [`read`](crate::Reg::read) this register and get [`err_warning_limit::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`err_warning_limit::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ErrWarningLimitSpec;
impl crate::RegisterSpec for ErrWarningLimitSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`err_warning_limit::R`](R) reader structure"]
impl crate::Readable for ErrWarningLimitSpec {}
#[doc = "`write(|w| ..)` method takes [`err_warning_limit::W`](W) writer structure"]
impl crate::Writable for ErrWarningLimitSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ERR_WARNING_LIMIT to value 0x60"]
impl crate::Resettable for ErrWarningLimitSpec {
    const RESET_VALUE: u32 = 0x60;
}
