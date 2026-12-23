#[doc = "Register `key2l` reader"]
pub type R = crate::R<Key2lSpec>;
#[doc = "Register `key2l` writer"]
pub type W = crate::W<Key2lSpec>;
#[doc = "Field `keyxl` reader - < the key for des, tdes, aes"]
pub type KeyxlR = crate::FieldReader<u32>;
#[doc = "Field `keyxl` writer - < the key for des, tdes, aes"]
pub type KeyxlW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - < the key for des, tdes, aes"]
    #[inline(always)]
    pub fn keyxl(&self) -> KeyxlR {
        KeyxlR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - < the key for des, tdes, aes"]
    #[inline(always)]
    pub fn keyxl(&mut self) -> KeyxlW<'_, Key2lSpec> {
        KeyxlW::new(self, 0)
    }
}
#[doc = "< key 2 low register\n\nYou can [`read`](crate::Reg::read) this register and get [`key2l::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`key2l::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Key2lSpec;
impl crate::RegisterSpec for Key2lSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`key2l::R`](R) reader structure"]
impl crate::Readable for Key2lSpec {}
#[doc = "`write(|w| ..)` method takes [`key2l::W`](W) writer structure"]
impl crate::Writable for Key2lSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets key2l to value 0"]
impl crate::Resettable for Key2lSpec {}
