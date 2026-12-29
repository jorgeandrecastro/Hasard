#[doc = "Register `SET_PARA_PURPOSE` writer"]
pub type W = crate::W<SetParaPurposeSpec>;
#[doc = "Field `PURPOSE_SET` writer - Set hmac parameter purpose."]
pub type PurposeSetW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
impl W {
    #[doc = "Bits 0:3 - Set hmac parameter purpose."]
    #[inline(always)]
    pub fn purpose_set(&mut self) -> PurposeSetW<'_, SetParaPurposeSpec> {
        PurposeSetW::new(self, 0)
    }
}
#[doc = "Configure purpose.\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`set_para_purpose::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SetParaPurposeSpec;
impl crate::RegisterSpec for SetParaPurposeSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`set_para_purpose::W`](W) writer structure"]
impl crate::Writable for SetParaPurposeSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets SET_PARA_PURPOSE to value 0"]
impl crate::Resettable for SetParaPurposeSpec {}
