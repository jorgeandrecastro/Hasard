#[doc = "Register `ICACHE_SYNC_INT_MAP` reader"]
pub type R = crate::R<IcacheSyncIntMapSpec>;
#[doc = "Register `ICACHE_SYNC_INT_MAP` writer"]
pub type W = crate::W<IcacheSyncIntMapSpec>;
#[doc = "Field `ICACHE_SYNC_INT_MAP` reader - reg_core0_icache_sync_int_map"]
pub type IcacheSyncIntMapR = crate::FieldReader;
#[doc = "Field `ICACHE_SYNC_INT_MAP` writer - reg_core0_icache_sync_int_map"]
pub type IcacheSyncIntMapW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
impl R {
    #[doc = "Bits 0:4 - reg_core0_icache_sync_int_map"]
    #[inline(always)]
    pub fn icache_sync_int_map(&self) -> IcacheSyncIntMapR {
        IcacheSyncIntMapR::new((self.bits & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:4 - reg_core0_icache_sync_int_map"]
    #[inline(always)]
    pub fn icache_sync_int_map(&mut self) -> IcacheSyncIntMapW<'_, IcacheSyncIntMapSpec> {
        IcacheSyncIntMapW::new(self, 0)
    }
}
#[doc = "icache sync intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`icache_sync_int_map::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`icache_sync_int_map::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IcacheSyncIntMapSpec;
impl crate::RegisterSpec for IcacheSyncIntMapSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`icache_sync_int_map::R`](R) reader structure"]
impl crate::Readable for IcacheSyncIntMapSpec {}
#[doc = "`write(|w| ..)` method takes [`icache_sync_int_map::W`](W) writer structure"]
impl crate::Writable for IcacheSyncIntMapSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ICACHE_SYNC_INT_MAP to value 0"]
impl crate::Resettable for IcacheSyncIntMapSpec {}
