#[doc = "Register `key3l` reader"]
pub type R = crate::R<Key3lSpec>;
#[doc = "Register `key3l` writer"]
pub type W = crate::W<Key3lSpec>;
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
    pub fn keyxl(&mut self) -> KeyxlW<'_, Key3lSpec> {
        KeyxlW::new(self, 0)
    }
}
#[doc = "< key 3 low register\n\nYou can [`read`](crate::Reg::read) this register and get [`key3l::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`key3l::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Key3lSpec;
impl crate::RegisterSpec for Key3lSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`key3l::R`](R) reader structure"]
impl crate::Readable for Key3lSpec {}
#[doc = "`write(|w| ..)` method takes [`key3l::W`](W) writer structure"]
impl crate::Writable for Key3lSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets key3l to value 0"]
impl crate::Resettable for Key3lSpec {}
