#[doc = "Register `CACHE_TAG_ACCESS_0` reader"]
pub type R = crate::R<CacheTagAccess0Spec>;
#[doc = "Register `CACHE_TAG_ACCESS_0` writer"]
pub type W = crate::W<CacheTagAccess0Spec>;
#[doc = "Field `CACHE_TAG_ACCESS_LOCK` reader - cache_tag_access_lock"]
pub type CacheTagAccessLockR = crate::BitReader;
#[doc = "Field `CACHE_TAG_ACCESS_LOCK` writer - cache_tag_access_lock"]
pub type CacheTagAccessLockW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - cache_tag_access_lock"]
    #[inline(always)]
    pub fn cache_tag_access_lock(&self) -> CacheTagAccessLockR {
        CacheTagAccessLockR::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - cache_tag_access_lock"]
    #[inline(always)]
    pub fn cache_tag_access_lock(&mut self) -> CacheTagAccessLockW<'_, CacheTagAccess0Spec> {
        CacheTagAccessLockW::new(self, 0)
    }
}
#[doc = "SENSITIVE_CACHE_TAG_ACCESS_0_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`cache_tag_access_0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cache_tag_access_0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CacheTagAccess0Spec;
impl crate::RegisterSpec for CacheTagAccess0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cache_tag_access_0::R`](R) reader structure"]
impl crate::Readable for CacheTagAccess0Spec {}
#[doc = "`write(|w| ..)` method takes [`cache_tag_access_0::W`](W) writer structure"]
impl crate::Writable for CacheTagAccess0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CACHE_TAG_ACCESS_0 to value 0"]
impl crate::Resettable for CacheTagAccess0Spec {}
