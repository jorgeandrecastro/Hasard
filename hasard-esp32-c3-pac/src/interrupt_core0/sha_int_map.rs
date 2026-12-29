#[doc = "Register `SHA_INT_MAP` reader"]
pub type R = crate::R<ShaIntMapSpec>;
#[doc = "Register `SHA_INT_MAP` writer"]
pub type W = crate::W<ShaIntMapSpec>;
#[doc = "Field `SHA_INT_MAP` reader - reg_core0_sha_int_map"]
pub type ShaIntMapR = crate::FieldReader;
#[doc = "Field `SHA_INT_MAP` writer - reg_core0_sha_int_map"]
pub type ShaIntMapW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
impl R {
    #[doc = "Bits 0:4 - reg_core0_sha_int_map"]
    #[inline(always)]
    pub fn sha_int_map(&self) -> ShaIntMapR {
        ShaIntMapR::new((self.bits & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:4 - reg_core0_sha_int_map"]
    #[inline(always)]
    pub fn sha_int_map(&mut self) -> ShaIntMapW<'_, ShaIntMapSpec> {
        ShaIntMapW::new(self, 0)
    }
}
#[doc = "sha intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`sha_int_map::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`sha_int_map::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ShaIntMapSpec;
impl crate::RegisterSpec for ShaIntMapSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`sha_int_map::R`](R) reader structure"]
impl crate::Readable for ShaIntMapSpec {}
#[doc = "`write(|w| ..)` method takes [`sha_int_map::W`](W) writer structure"]
impl crate::Writable for ShaIntMapSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets SHA_INT_MAP to value 0"]
impl crate::Resettable for ShaIntMapSpec {}
