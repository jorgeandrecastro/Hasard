#[doc = "Register `ICACHE_SYNC_SIZE` reader"]
pub type R = crate::R<IcacheSyncSizeSpec>;
#[doc = "Register `ICACHE_SYNC_SIZE` writer"]
pub type W = crate::W<IcacheSyncSizeSpec>;
#[doc = "Field `ICACHE_SYNC_SIZE` reader - The bits are used to configure the length for sync operations. The bits are the counts of cache block. It should be combined with ICACHE_SYNC_ADDR_REG."]
pub type IcacheSyncSizeR = crate::FieldReader<u32>;
#[doc = "Field `ICACHE_SYNC_SIZE` writer - The bits are used to configure the length for sync operations. The bits are the counts of cache block. It should be combined with ICACHE_SYNC_ADDR_REG."]
pub type IcacheSyncSizeW<'a, REG> = crate::FieldWriter<'a, REG, 23, u32>;
impl R {
    #[doc = "Bits 0:22 - The bits are used to configure the length for sync operations. The bits are the counts of cache block. It should be combined with ICACHE_SYNC_ADDR_REG."]
    #[inline(always)]
    pub fn icache_sync_size(&self) -> IcacheSyncSizeR {
        IcacheSyncSizeR::new(self.bits & 0x007f_ffff)
    }
}
impl W {
    #[doc = "Bits 0:22 - The bits are used to configure the length for sync operations. The bits are the counts of cache block. It should be combined with ICACHE_SYNC_ADDR_REG."]
    #[inline(always)]
    pub fn icache_sync_size(&mut self) -> IcacheSyncSizeW<'_, IcacheSyncSizeSpec> {
        IcacheSyncSizeW::new(self, 0)
    }
}
#[doc = "This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`icache_sync_size::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`icache_sync_size::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IcacheSyncSizeSpec;
impl crate::RegisterSpec for IcacheSyncSizeSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`icache_sync_size::R`](R) reader structure"]
impl crate::Readable for IcacheSyncSizeSpec {}
#[doc = "`write(|w| ..)` method takes [`icache_sync_size::W`](W) writer structure"]
impl crate::Writable for IcacheSyncSizeSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ICACHE_SYNC_SIZE to value 0"]
impl crate::Resettable for IcacheSyncSizeSpec {}
