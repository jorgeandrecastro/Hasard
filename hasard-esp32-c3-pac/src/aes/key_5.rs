#[doc = "Register `KEY_5` reader"]
pub type R = crate::R<Key5Spec>;
#[doc = "Register `KEY_5` writer"]
pub type W = crate::W<Key5Spec>;
#[doc = "Field `KEY_5` reader - This bits stores key_5 that is a part of key material."]
pub type Key5R = crate::FieldReader<u32>;
#[doc = "Field `KEY_5` writer - This bits stores key_5 that is a part of key material."]
pub type Key5W<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - This bits stores key_5 that is a part of key material."]
    #[inline(always)]
    pub fn key_5(&self) -> Key5R {
        Key5R::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - This bits stores key_5 that is a part of key material."]
    #[inline(always)]
    pub fn key_5(&mut self) -> Key5W<'_, Key5Spec> {
        Key5W::new(self, 0)
    }
}
#[doc = "Key material key_5 configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`key_5::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`key_5::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Key5Spec;
impl crate::RegisterSpec for Key5Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`key_5::R`](R) reader structure"]
impl crate::Readable for Key5Spec {}
#[doc = "`write(|w| ..)` method takes [`key_5::W`](W) writer structure"]
impl crate::Writable for Key5Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets KEY_5 to value 0"]
impl crate::Resettable for Key5Spec {}
