#[doc = "Register `KEY_6` reader"]
pub type R = crate::R<Key6Spec>;
#[doc = "Register `KEY_6` writer"]
pub type W = crate::W<Key6Spec>;
#[doc = "Field `KEY_6` reader - This bits stores key_6 that is a part of key material."]
pub type Key6R = crate::FieldReader<u32>;
#[doc = "Field `KEY_6` writer - This bits stores key_6 that is a part of key material."]
pub type Key6W<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - This bits stores key_6 that is a part of key material."]
    #[inline(always)]
    pub fn key_6(&self) -> Key6R {
        Key6R::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - This bits stores key_6 that is a part of key material."]
    #[inline(always)]
    pub fn key_6(&mut self) -> Key6W<'_, Key6Spec> {
        Key6W::new(self, 0)
    }
}
#[doc = "Key material key_6 configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`key_6::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`key_6::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Key6Spec;
impl crate::RegisterSpec for Key6Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`key_6::R`](R) reader structure"]
impl crate::Readable for Key6Spec {}
#[doc = "`write(|w| ..)` method takes [`key_6::W`](W) writer structure"]
impl crate::Writable for Key6Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets KEY_6 to value 0"]
impl crate::Resettable for Key6Spec {}
