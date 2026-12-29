#[doc = "Register `KEY_4` reader"]
pub type R = crate::R<Key4Spec>;
#[doc = "Register `KEY_4` writer"]
pub type W = crate::W<Key4Spec>;
#[doc = "Field `KEY_4` reader - This bits stores key_4 that is a part of key material."]
pub type Key4R = crate::FieldReader<u32>;
#[doc = "Field `KEY_4` writer - This bits stores key_4 that is a part of key material."]
pub type Key4W<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - This bits stores key_4 that is a part of key material."]
    #[inline(always)]
    pub fn key_4(&self) -> Key4R {
        Key4R::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - This bits stores key_4 that is a part of key material."]
    #[inline(always)]
    pub fn key_4(&mut self) -> Key4W<'_, Key4Spec> {
        Key4W::new(self, 0)
    }
}
#[doc = "Key material key_4 configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`key_4::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`key_4::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Key4Spec;
impl crate::RegisterSpec for Key4Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`key_4::R`](R) reader structure"]
impl crate::Readable for Key4Spec {}
#[doc = "`write(|w| ..)` method takes [`key_4::W`](W) writer structure"]
impl crate::Writable for Key4Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets KEY_4 to value 0"]
impl crate::Resettable for Key4Spec {}
