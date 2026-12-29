#[doc = "Register `SET_PARA_KEY` writer"]
pub type W = crate::W<SetParaKeySpec>;
#[doc = "Field `KEY_SET` writer - Set hmac parameter key."]
pub type KeySetW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
impl W {
    #[doc = "Bits 0:2 - Set hmac parameter key."]
    #[inline(always)]
    pub fn key_set(&mut self) -> KeySetW<'_, SetParaKeySpec> {
        KeySetW::new(self, 0)
    }
}
#[doc = "Configure key.\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`set_para_key::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SetParaKeySpec;
impl crate::RegisterSpec for SetParaKeySpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`set_para_key::W`](W) writer structure"]
impl crate::Writable for SetParaKeySpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets SET_PARA_KEY to value 0"]
impl crate::Resettable for SetParaKeySpec {}
