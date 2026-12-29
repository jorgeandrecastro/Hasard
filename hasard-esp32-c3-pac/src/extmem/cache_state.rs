#[doc = "Register `CACHE_STATE` reader"]
pub type R = crate::R<CacheStateSpec>;
#[doc = "Field `ICACHE_STATE` reader - The bit is used to indicate whether icache main fsm is in idle state or not. 1: in idle state, 0: not in idle state"]
pub type IcacheStateR = crate::FieldReader<u16>;
impl R {
    #[doc = "Bits 0:11 - The bit is used to indicate whether icache main fsm is in idle state or not. 1: in idle state, 0: not in idle state"]
    #[inline(always)]
    pub fn icache_state(&self) -> IcacheStateR {
        IcacheStateR::new((self.bits & 0x0fff) as u16)
    }
}
#[doc = "This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`cache_state::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CacheStateSpec;
impl crate::RegisterSpec for CacheStateSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cache_state::R`](R) reader structure"]
impl crate::Readable for CacheStateSpec {}
#[doc = "`reset()` method sets CACHE_STATE to value 0x01"]
impl crate::Resettable for CacheStateSpec {
    const RESET_VALUE: u32 = 0x01;
}
