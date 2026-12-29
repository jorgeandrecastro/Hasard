#[doc = "Register `ICACHE_PRELOAD_SIZE` reader"]
pub type R = crate::R<IcachePreloadSizeSpec>;
#[doc = "Register `ICACHE_PRELOAD_SIZE` writer"]
pub type W = crate::W<IcachePreloadSizeSpec>;
#[doc = "Field `ICACHE_PRELOAD_SIZE` reader - The bits are used to configure the length for preload operation. The bits are the counts of cache block. It should be combined with ICACHE_PRELOAD_ADDR_REG.."]
pub type IcachePreloadSizeR = crate::FieldReader<u16>;
#[doc = "Field `ICACHE_PRELOAD_SIZE` writer - The bits are used to configure the length for preload operation. The bits are the counts of cache block. It should be combined with ICACHE_PRELOAD_ADDR_REG.."]
pub type IcachePreloadSizeW<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
impl R {
    #[doc = "Bits 0:15 - The bits are used to configure the length for preload operation. The bits are the counts of cache block. It should be combined with ICACHE_PRELOAD_ADDR_REG.."]
    #[inline(always)]
    pub fn icache_preload_size(&self) -> IcachePreloadSizeR {
        IcachePreloadSizeR::new((self.bits & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15 - The bits are used to configure the length for preload operation. The bits are the counts of cache block. It should be combined with ICACHE_PRELOAD_ADDR_REG.."]
    #[inline(always)]
    pub fn icache_preload_size(&mut self) -> IcachePreloadSizeW<'_, IcachePreloadSizeSpec> {
        IcachePreloadSizeW::new(self, 0)
    }
}
#[doc = "This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`icache_preload_size::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`icache_preload_size::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IcachePreloadSizeSpec;
impl crate::RegisterSpec for IcachePreloadSizeSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`icache_preload_size::R`](R) reader structure"]
impl crate::Readable for IcachePreloadSizeSpec {}
#[doc = "`write(|w| ..)` method takes [`icache_preload_size::W`](W) writer structure"]
impl crate::Writable for IcachePreloadSizeSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ICACHE_PRELOAD_SIZE to value 0"]
impl crate::Resettable for IcachePreloadSizeSpec {}
