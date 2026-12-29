#[doc = "Register `CACHE_MMU_ACCESS_0` reader"]
pub type R = crate::R<CacheMmuAccess0Spec>;
#[doc = "Register `CACHE_MMU_ACCESS_0` writer"]
pub type W = crate::W<CacheMmuAccess0Spec>;
#[doc = "Field `CACHE_MMU_ACCESS_LOCK` reader - cache_mmu_access_lock"]
pub type CacheMmuAccessLockR = crate::BitReader;
#[doc = "Field `CACHE_MMU_ACCESS_LOCK` writer - cache_mmu_access_lock"]
pub type CacheMmuAccessLockW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - cache_mmu_access_lock"]
    #[inline(always)]
    pub fn cache_mmu_access_lock(&self) -> CacheMmuAccessLockR {
        CacheMmuAccessLockR::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - cache_mmu_access_lock"]
    #[inline(always)]
    pub fn cache_mmu_access_lock(&mut self) -> CacheMmuAccessLockW<'_, CacheMmuAccess0Spec> {
        CacheMmuAccessLockW::new(self, 0)
    }
}
#[doc = "SENSITIVE_CACHE_MMU_ACCESS_0_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`cache_mmu_access_0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cache_mmu_access_0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CacheMmuAccess0Spec;
impl crate::RegisterSpec for CacheMmuAccess0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cache_mmu_access_0::R`](R) reader structure"]
impl crate::Readable for CacheMmuAccess0Spec {}
#[doc = "`write(|w| ..)` method takes [`cache_mmu_access_0::W`](W) writer structure"]
impl crate::Writable for CacheMmuAccess0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CACHE_MMU_ACCESS_0 to value 0"]
impl crate::Resettable for CacheMmuAccess0Spec {}
