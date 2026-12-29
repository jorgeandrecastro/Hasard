#[doc = "Register `ICACHE_PRELOAD_ADDR` reader"]
pub type R = crate::R<IcachePreloadAddrSpec>;
#[doc = "Register `ICACHE_PRELOAD_ADDR` writer"]
pub type W = crate::W<IcachePreloadAddrSpec>;
#[doc = "Field `ICACHE_PRELOAD_ADDR` reader - The bits are used to configure the start virtual address for preload operation. It should be combined with ICACHE_PRELOAD_SIZE_REG."]
pub type IcachePreloadAddrR = crate::FieldReader<u32>;
#[doc = "Field `ICACHE_PRELOAD_ADDR` writer - The bits are used to configure the start virtual address for preload operation. It should be combined with ICACHE_PRELOAD_SIZE_REG."]
pub type IcachePreloadAddrW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - The bits are used to configure the start virtual address for preload operation. It should be combined with ICACHE_PRELOAD_SIZE_REG."]
    #[inline(always)]
    pub fn icache_preload_addr(&self) -> IcachePreloadAddrR {
        IcachePreloadAddrR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - The bits are used to configure the start virtual address for preload operation. It should be combined with ICACHE_PRELOAD_SIZE_REG."]
    #[inline(always)]
    pub fn icache_preload_addr(&mut self) -> IcachePreloadAddrW<'_, IcachePreloadAddrSpec> {
        IcachePreloadAddrW::new(self, 0)
    }
}
#[doc = "This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`icache_preload_addr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`icache_preload_addr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IcachePreloadAddrSpec;
impl crate::RegisterSpec for IcachePreloadAddrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`icache_preload_addr::R`](R) reader structure"]
impl crate::Readable for IcachePreloadAddrSpec {}
#[doc = "`write(|w| ..)` method takes [`icache_preload_addr::W`](W) writer structure"]
impl crate::Writable for IcachePreloadAddrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ICACHE_PRELOAD_ADDR to value 0"]
impl crate::Resettable for IcachePreloadAddrSpec {}
