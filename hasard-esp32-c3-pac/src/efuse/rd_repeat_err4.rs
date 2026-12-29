#[doc = "Register `RD_REPEAT_ERR4` reader"]
pub type R = crate::R<RdRepeatErr4Spec>;
#[doc = "Field `RPT4_RESERVED4_ERR` reader - Reserved."]
pub type Rpt4Reserved4ErrR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:23 - Reserved."]
    #[inline(always)]
    pub fn rpt4_reserved4_err(&self) -> Rpt4Reserved4ErrR {
        Rpt4Reserved4ErrR::new(self.bits & 0x00ff_ffff)
    }
}
#[doc = "Programming error record register 4 of BLOCK0.\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_repeat_err4::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RdRepeatErr4Spec;
impl crate::RegisterSpec for RdRepeatErr4Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rd_repeat_err4::R`](R) reader structure"]
impl crate::Readable for RdRepeatErr4Spec {}
#[doc = "`reset()` method sets RD_REPEAT_ERR4 to value 0"]
impl crate::Resettable for RdRepeatErr4Spec {}
