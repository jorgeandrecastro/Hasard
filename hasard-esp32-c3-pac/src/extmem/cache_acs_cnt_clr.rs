#[doc = "Register `CACHE_ACS_CNT_CLR` writer"]
pub type W = crate::W<CacheAcsCntClrSpec>;
#[doc = "Field `IBUS_ACS_CNT_CLR` writer - The bit is used to clear ibus counter."]
pub type IbusAcsCntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `DBUS_ACS_CNT_CLR` writer - The bit is used to clear dbus counter."]
pub type DbusAcsCntClrW<'a, REG> = crate::BitWriter<'a, REG>;
impl W {
    #[doc = "Bit 0 - The bit is used to clear ibus counter."]
    #[inline(always)]
    pub fn ibus_acs_cnt_clr(&mut self) -> IbusAcsCntClrW<'_, CacheAcsCntClrSpec> {
        IbusAcsCntClrW::new(self, 0)
    }
    #[doc = "Bit 1 - The bit is used to clear dbus counter."]
    #[inline(always)]
    pub fn dbus_acs_cnt_clr(&mut self) -> DbusAcsCntClrW<'_, CacheAcsCntClrSpec> {
        DbusAcsCntClrW::new(self, 1)
    }
}
#[doc = "This description will be updated in the near future.\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cache_acs_cnt_clr::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CacheAcsCntClrSpec;
impl crate::RegisterSpec for CacheAcsCntClrSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`cache_acs_cnt_clr::W`](W) writer structure"]
impl crate::Writable for CacheAcsCntClrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CACHE_ACS_CNT_CLR to value 0"]
impl crate::Resettable for CacheAcsCntClrSpec {}
