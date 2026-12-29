#[doc = "Register `CACHE_ILG_INT_CLR` writer"]
pub type W = crate::W<CacheIlgIntClrSpec>;
#[doc = "Field `ICACHE_SYNC_OP_FAULT_INT_CLR` writer - The bit is used to clear interrupt by sync configurations fault."]
pub type IcacheSyncOpFaultIntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ICACHE_PRELOAD_OP_FAULT_INT_CLR` writer - The bit is used to clear interrupt by preload configurations fault."]
pub type IcachePreloadOpFaultIntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `MMU_ENTRY_FAULT_INT_CLR` writer - The bit is used to clear interrupt by mmu entry fault."]
pub type MmuEntryFaultIntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `IBUS_CNT_OVF_INT_CLR` writer - The bit is used to clear interrupt by ibus counter overflow."]
pub type IbusCntOvfIntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `DBUS_CNT_OVF_INT_CLR` writer - The bit is used to clear interrupt by dbus counter overflow."]
pub type DbusCntOvfIntClrW<'a, REG> = crate::BitWriter<'a, REG>;
impl W {
    #[doc = "Bit 0 - The bit is used to clear interrupt by sync configurations fault."]
    #[inline(always)]
    pub fn icache_sync_op_fault_int_clr(&mut self) -> IcacheSyncOpFaultIntClrW<'_, CacheIlgIntClrSpec> {
        IcacheSyncOpFaultIntClrW::new(self, 0)
    }
    #[doc = "Bit 1 - The bit is used to clear interrupt by preload configurations fault."]
    #[inline(always)]
    pub fn icache_preload_op_fault_int_clr(&mut self) -> IcachePreloadOpFaultIntClrW<'_, CacheIlgIntClrSpec> {
        IcachePreloadOpFaultIntClrW::new(self, 1)
    }
    #[doc = "Bit 5 - The bit is used to clear interrupt by mmu entry fault."]
    #[inline(always)]
    pub fn mmu_entry_fault_int_clr(&mut self) -> MmuEntryFaultIntClrW<'_, CacheIlgIntClrSpec> {
        MmuEntryFaultIntClrW::new(self, 5)
    }
    #[doc = "Bit 7 - The bit is used to clear interrupt by ibus counter overflow."]
    #[inline(always)]
    pub fn ibus_cnt_ovf_int_clr(&mut self) -> IbusCntOvfIntClrW<'_, CacheIlgIntClrSpec> {
        IbusCntOvfIntClrW::new(self, 7)
    }
    #[doc = "Bit 8 - The bit is used to clear interrupt by dbus counter overflow."]
    #[inline(always)]
    pub fn dbus_cnt_ovf_int_clr(&mut self) -> DbusCntOvfIntClrW<'_, CacheIlgIntClrSpec> {
        DbusCntOvfIntClrW::new(self, 8)
    }
}
#[doc = "This description will be updated in the near future.\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cache_ilg_int_clr::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CacheIlgIntClrSpec;
impl crate::RegisterSpec for CacheIlgIntClrSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`cache_ilg_int_clr::W`](W) writer structure"]
impl crate::Writable for CacheIlgIntClrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CACHE_ILG_INT_CLR to value 0"]
impl crate::Resettable for CacheIlgIntClrSpec {}
