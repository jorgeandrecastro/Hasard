#[doc = "Register `QUERY_CHECK` reader"]
pub type R = crate::R<QueryCheckSpec>;
#[doc = "Field `MD_ERROR` reader - MD checkout result. 1'b0: MD check pass, 1'b1: MD check fail"]
pub type MdErrorR = crate::BitReader;
#[doc = "Field `PADDING_BAD` reader - padding checkout result. 1'b0: a good padding, 1'b1: a bad padding"]
pub type PaddingBadR = crate::BitReader;
impl R {
    #[doc = "Bit 0 - MD checkout result. 1'b0: MD check pass, 1'b1: MD check fail"]
    #[inline(always)]
    pub fn md_error(&self) -> MdErrorR {
        MdErrorR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - padding checkout result. 1'b0: a good padding, 1'b1: a bad padding"]
    #[inline(always)]
    pub fn padding_bad(&self) -> PaddingBadR {
        PaddingBadR::new(((self.bits >> 1) & 1) != 0)
    }
}
#[doc = "DS query check result register\n\nYou can [`read`](crate::Reg::read) this register and get [`query_check::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct QueryCheckSpec;
impl crate::RegisterSpec for QueryCheckSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`query_check::R`](R) reader structure"]
impl crate::Readable for QueryCheckSpec {}
#[doc = "`reset()` method sets QUERY_CHECK to value 0"]
impl crate::Resettable for QueryCheckSpec {}
