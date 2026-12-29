#[doc = "Register `RD_REPEAT_DATA4` reader"]
pub type R = crate::R<RdRepeatData4Spec>;
#[doc = "Field `RPT4_RESERVED4` reader - Reserved (used for four backups method)."]
pub type Rpt4Reserved4R = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:23 - Reserved (used for four backups method)."]
    #[inline(always)]
    pub fn rpt4_reserved4(&self) -> Rpt4Reserved4R {
        Rpt4Reserved4R::new(self.bits & 0x00ff_ffff)
    }
}
#[doc = "BLOCK0 data register 5.\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_repeat_data4::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RdRepeatData4Spec;
impl crate::RegisterSpec for RdRepeatData4Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rd_repeat_data4::R`](R) reader structure"]
impl crate::Readable for RdRepeatData4Spec {}
#[doc = "`reset()` method sets RD_REPEAT_DATA4 to value 0"]
impl crate::Resettable for RdRepeatData4Spec {}
