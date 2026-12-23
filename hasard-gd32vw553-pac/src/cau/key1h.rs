#[doc = "Register `key1h` reader"]
pub type R = crate::R<Key1hSpec>;
#[doc = "Register `key1h` writer"]
pub type W = crate::W<Key1hSpec>;
#[doc = "Field `keyxh` reader - < the key for des, tdes, aes"]
pub type KeyxhR = crate::FieldReader<u32>;
#[doc = "Field `keyxh` writer - < the key for des, tdes, aes"]
pub type KeyxhW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - < the key for des, tdes, aes"]
    #[inline(always)]
    pub fn keyxh(&self) -> KeyxhR {
        KeyxhR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - < the key for des, tdes, aes"]
    #[inline(always)]
    pub fn keyxh(&mut self) -> KeyxhW<'_, Key1hSpec> {
        KeyxhW::new(self, 0)
    }
}
#[doc = "< key 1 high register\n\nYou can [`read`](crate::Reg::read) this register and get [`key1h::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`key1h::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Key1hSpec;
impl crate::RegisterSpec for Key1hSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`key1h::R`](R) reader structure"]
impl crate::Readable for Key1hSpec {}
#[doc = "`write(|w| ..)` method takes [`key1h::W`](W) writer structure"]
impl crate::Writable for Key1hSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets key1h to value 0"]
impl crate::Resettable for Key1hSpec {}
