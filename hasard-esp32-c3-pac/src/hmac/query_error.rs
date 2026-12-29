#[doc = "Register `QUERY_ERROR` reader"]
pub type R = crate::R<QueryErrorSpec>;
#[doc = "Field `QUERY_CHECK` reader - Hmac configuration state. 0: key are agree with purpose. 1: error"]
pub type QueryCheckR = crate::BitReader;
impl R {
    #[doc = "Bit 0 - Hmac configuration state. 0: key are agree with purpose. 1: error"]
    #[inline(always)]
    pub fn query_check(&self) -> QueryCheckR {
        QueryCheckR::new((self.bits & 1) != 0)
    }
}
#[doc = "Error register.\n\nYou can [`read`](crate::Reg::read) this register and get [`query_error::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct QueryErrorSpec;
impl crate::RegisterSpec for QueryErrorSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`query_error::R`](R) reader structure"]
impl crate::Readable for QueryErrorSpec {}
#[doc = "`reset()` method sets QUERY_ERROR to value 0"]
impl crate::Resettable for QueryErrorSpec {}
