#[doc = "Register `C0RE_0_LASTPC_BEFORE_EXCEPTION` reader"]
pub type R = crate::R<C0re0LastpcBeforeExceptionSpec>;
#[doc = "Field `CORE_0_LASTPC_BEFORE_EXC` reader - reg_core_0_lastpc_before_exc"]
pub type Core0LastpcBeforeExcR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - reg_core_0_lastpc_before_exc"]
    #[inline(always)]
    pub fn core_0_lastpc_before_exc(&self) -> Core0LastpcBeforeExcR {
        Core0LastpcBeforeExcR::new(self.bits)
    }
}
#[doc = "ASSIST_DEBUG_C0RE_0_LASTPC_BEFORE_EXCEPTION\n\nYou can [`read`](crate::Reg::read) this register and get [`c0re_0_lastpc_before_exception::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct C0re0LastpcBeforeExceptionSpec;
impl crate::RegisterSpec for C0re0LastpcBeforeExceptionSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`c0re_0_lastpc_before_exception::R`](R) reader structure"]
impl crate::Readable for C0re0LastpcBeforeExceptionSpec {}
#[doc = "`reset()` method sets C0RE_0_LASTPC_BEFORE_EXCEPTION to value 0"]
impl crate::Resettable for C0re0LastpcBeforeExceptionSpec {}
