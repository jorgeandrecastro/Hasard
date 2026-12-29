#[doc = "Register `CACHE_CORE0_ACS_INT_MAP` reader"]
pub type R = crate::R<CacheCore0AcsIntMapSpec>;
#[doc = "Register `CACHE_CORE0_ACS_INT_MAP` writer"]
pub type W = crate::W<CacheCore0AcsIntMapSpec>;
#[doc = "Field `CACHE_CORE0_ACS_INT_MAP` reader - reg_core0_cache_core0_acs_int_map"]
pub type CacheCore0AcsIntMapR = crate::FieldReader;
#[doc = "Field `CACHE_CORE0_ACS_INT_MAP` writer - reg_core0_cache_core0_acs_int_map"]
pub type CacheCore0AcsIntMapW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
impl R {
    #[doc = "Bits 0:4 - reg_core0_cache_core0_acs_int_map"]
    #[inline(always)]
    pub fn cache_core0_acs_int_map(&self) -> CacheCore0AcsIntMapR {
        CacheCore0AcsIntMapR::new((self.bits & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:4 - reg_core0_cache_core0_acs_int_map"]
    #[inline(always)]
    pub fn cache_core0_acs_int_map(&mut self) -> CacheCore0AcsIntMapW<'_, CacheCore0AcsIntMapSpec> {
        CacheCore0AcsIntMapW::new(self, 0)
    }
}
#[doc = "mac intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`cache_core0_acs_int_map::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cache_core0_acs_int_map::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CacheCore0AcsIntMapSpec;
impl crate::RegisterSpec for CacheCore0AcsIntMapSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cache_core0_acs_int_map::R`](R) reader structure"]
impl crate::Readable for CacheCore0AcsIntMapSpec {}
#[doc = "`write(|w| ..)` method takes [`cache_core0_acs_int_map::W`](W) writer structure"]
impl crate::Writable for CacheCore0AcsIntMapSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CACHE_CORE0_ACS_INT_MAP to value 0"]
impl crate::Resettable for CacheCore0AcsIntMapSpec {}
