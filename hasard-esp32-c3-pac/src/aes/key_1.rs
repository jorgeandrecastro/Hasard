#[doc = "Register `KEY_1` reader"]
pub type R = crate::R<Key1Spec>;
#[doc = "Register `KEY_1` writer"]
pub type W = crate::W<Key1Spec>;
#[doc = "Field `KEY_1` reader - This bits stores key_1 that is a part of key material."]
pub type Key1R = crate::FieldReader<u32>;
#[doc = "Field `KEY_1` writer - This bits stores key_1 that is a part of key material."]
pub type Key1W<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - This bits stores key_1 that is a part of key material."]
    #[inline(always)]
    pub fn key_1(&self) -> Key1R {
        Key1R::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - This bits stores key_1 that is a part of key material."]
    #[inline(always)]
    pub fn key_1(&mut self) -> Key1W<'_, Key1Spec> {
        Key1W::new(self, 0)
    }
}
#[doc = "Key material key_1 configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`key_1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`key_1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Key1Spec;
impl crate::RegisterSpec for Key1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`key_1::R`](R) reader structure"]
impl crate::Readable for Key1Spec {}
#[doc = "`write(|w| ..)` method takes [`key_1::W`](W) writer structure"]
impl crate::Writable for Key1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets KEY_1 to value 0"]
impl crate::Resettable for Key1Spec {}
