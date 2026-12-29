#[doc = "Register `QUERY_IDLE` reader"]
pub type R = crate::R<QueryIdleSpec>;
#[doc = "Field `QUERY_IDLE` reader - query rsa idle. 1'b0: busy, 1'b1: idle"]
pub type QueryIdleR = crate::BitReader;
impl R {
    #[doc = "Bit 0 - query rsa idle. 1'b0: busy, 1'b1: idle"]
    #[inline(always)]
    pub fn query_idle(&self) -> QueryIdleR {
        QueryIdleR::new((self.bits & 1) != 0)
    }
}
#[doc = "RSA query idle register\n\nYou can [`read`](crate::Reg::read) this register and get [`query_idle::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct QueryIdleSpec;
impl crate::RegisterSpec for QueryIdleSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`query_idle::R`](R) reader structure"]
impl crate::Readable for QueryIdleSpec {}
#[doc = "`reset()` method sets QUERY_IDLE to value 0"]
impl crate::Resettable for QueryIdleSpec {}
