#[doc = "Register `key0h` reader"]
pub type R = crate::R<Key0hSpec>;
#[doc = "Register `key0h` writer"]
pub type W = crate::W<Key0hSpec>;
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
    pub fn keyxh(&mut self) -> KeyxhW<'_, Key0hSpec> {
        KeyxhW::new(self, 0)
    }
}
#[doc = "< key 0 high register\n\nYou can [`read`](crate::Reg::read) this register and get [`key0h::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`key0h::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Key0hSpec;
impl crate::RegisterSpec for Key0hSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`key0h::R`](R) reader structure"]
impl crate::Readable for Key0hSpec {}
#[doc = "`write(|w| ..)` method takes [`key0h::W`](W) writer structure"]
impl crate::Writable for Key0hSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets key0h to value 0"]
impl crate::Resettable for Key0hSpec {}
