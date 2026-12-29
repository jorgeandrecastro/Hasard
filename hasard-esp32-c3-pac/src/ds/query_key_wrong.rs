#[doc = "Register `QUERY_KEY_WRONG` reader"]
pub type R = crate::R<QueryKeyWrongSpec>;
#[doc = "Field `QUERY_KEY_WRONG` reader - digital signature key wrong counter"]
pub type QueryKeyWrongR = crate::FieldReader;
impl R {
    #[doc = "Bits 0:3 - digital signature key wrong counter"]
    #[inline(always)]
    pub fn query_key_wrong(&self) -> QueryKeyWrongR {
        QueryKeyWrongR::new((self.bits & 0x0f) as u8)
    }
}
#[doc = "DS query key-wrong counter register\n\nYou can [`read`](crate::Reg::read) this register and get [`query_key_wrong::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct QueryKeyWrongSpec;
impl crate::RegisterSpec for QueryKeyWrongSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`query_key_wrong::R`](R) reader structure"]
impl crate::Readable for QueryKeyWrongSpec {}
#[doc = "`reset()` method sets QUERY_KEY_WRONG to value 0"]
impl crate::Resettable for QueryKeyWrongSpec {}
