#[doc = "Register `KEY_3` reader"]
pub type R = crate::R<Key3Spec>;
#[doc = "Register `KEY_3` writer"]
pub type W = crate::W<Key3Spec>;
#[doc = "Field `KEY_3` reader - This bits stores key_3 that is a part of key material."]
pub type Key3R = crate::FieldReader<u32>;
#[doc = "Field `KEY_3` writer - This bits stores key_3 that is a part of key material."]
pub type Key3W<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - This bits stores key_3 that is a part of key material."]
    #[inline(always)]
    pub fn key_3(&self) -> Key3R {
        Key3R::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - This bits stores key_3 that is a part of key material."]
    #[inline(always)]
    pub fn key_3(&mut self) -> Key3W<'_, Key3Spec> {
        Key3W::new(self, 0)
    }
}
#[doc = "Key material key_3 configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`key_3::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`key_3::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Key3Spec;
impl crate::RegisterSpec for Key3Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`key_3::R`](R) reader structure"]
impl crate::Readable for Key3Spec {}
#[doc = "`write(|w| ..)` method takes [`key_3::W`](W) writer structure"]
impl crate::Writable for Key3Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets KEY_3 to value 0"]
impl crate::Resettable for Key3Spec {}
