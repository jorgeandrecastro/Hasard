#[doc = "Register `KEY_2` reader"]
pub type R = crate::R<Key2Spec>;
#[doc = "Register `KEY_2` writer"]
pub type W = crate::W<Key2Spec>;
#[doc = "Field `KEY_2` reader - This bits stores key_2 that is a part of key material."]
pub type Key2R = crate::FieldReader<u32>;
#[doc = "Field `KEY_2` writer - This bits stores key_2 that is a part of key material."]
pub type Key2W<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - This bits stores key_2 that is a part of key material."]
    #[inline(always)]
    pub fn key_2(&self) -> Key2R {
        Key2R::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - This bits stores key_2 that is a part of key material."]
    #[inline(always)]
    pub fn key_2(&mut self) -> Key2W<'_, Key2Spec> {
        Key2W::new(self, 0)
    }
}
#[doc = "Key material key_2 configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`key_2::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`key_2::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Key2Spec;
impl crate::RegisterSpec for Key2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`key_2::R`](R) reader structure"]
impl crate::Readable for Key2Spec {}
#[doc = "`write(|w| ..)` method takes [`key_2::W`](W) writer structure"]
impl crate::Writable for Key2Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets KEY_2 to value 0"]
impl crate::Resettable for Key2Spec {}
