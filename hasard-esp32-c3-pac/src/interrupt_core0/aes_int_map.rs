#[doc = "Register `AES_INT_MAP` reader"]
pub type R = crate::R<AesIntMapSpec>;
#[doc = "Register `AES_INT_MAP` writer"]
pub type W = crate::W<AesIntMapSpec>;
#[doc = "Field `AES_INT_MAP` reader - reg_core0_aes_int_map"]
pub type AesIntMapR = crate::FieldReader;
#[doc = "Field `AES_INT_MAP` writer - reg_core0_aes_int_map"]
pub type AesIntMapW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
impl R {
    #[doc = "Bits 0:4 - reg_core0_aes_int_map"]
    #[inline(always)]
    pub fn aes_int_map(&self) -> AesIntMapR {
        AesIntMapR::new((self.bits & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:4 - reg_core0_aes_int_map"]
    #[inline(always)]
    pub fn aes_int_map(&mut self) -> AesIntMapW<'_, AesIntMapSpec> {
        AesIntMapW::new(self, 0)
    }
}
#[doc = "aes intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`aes_int_map::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`aes_int_map::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct AesIntMapSpec;
impl crate::RegisterSpec for AesIntMapSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`aes_int_map::R`](R) reader structure"]
impl crate::Readable for AesIntMapSpec {}
#[doc = "`write(|w| ..)` method takes [`aes_int_map::W`](W) writer structure"]
impl crate::Writable for AesIntMapSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets AES_INT_MAP to value 0"]
impl crate::Resettable for AesIntMapSpec {}
