#[doc = "Register `ICACHE_LOCK_ADDR` reader"]
pub type R = crate::R<IcacheLockAddrSpec>;
#[doc = "Register `ICACHE_LOCK_ADDR` writer"]
pub type W = crate::W<IcacheLockAddrSpec>;
#[doc = "Field `ICACHE_LOCK_ADDR` reader - The bits are used to configure the start virtual address for lock operations. It should be combined with ICACHE_LOCK_SIZE_REG."]
pub type IcacheLockAddrR = crate::FieldReader<u32>;
#[doc = "Field `ICACHE_LOCK_ADDR` writer - The bits are used to configure the start virtual address for lock operations. It should be combined with ICACHE_LOCK_SIZE_REG."]
pub type IcacheLockAddrW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - The bits are used to configure the start virtual address for lock operations. It should be combined with ICACHE_LOCK_SIZE_REG."]
    #[inline(always)]
    pub fn icache_lock_addr(&self) -> IcacheLockAddrR {
        IcacheLockAddrR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - The bits are used to configure the start virtual address for lock operations. It should be combined with ICACHE_LOCK_SIZE_REG."]
    #[inline(always)]
    pub fn icache_lock_addr(&mut self) -> IcacheLockAddrW<'_, IcacheLockAddrSpec> {
        IcacheLockAddrW::new(self, 0)
    }
}
#[doc = "This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`icache_lock_addr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`icache_lock_addr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IcacheLockAddrSpec;
impl crate::RegisterSpec for IcacheLockAddrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`icache_lock_addr::R`](R) reader structure"]
impl crate::Readable for IcacheLockAddrSpec {}
#[doc = "`write(|w| ..)` method takes [`icache_lock_addr::W`](W) writer structure"]
impl crate::Writable for IcacheLockAddrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ICACHE_LOCK_ADDR to value 0"]
impl crate::Resettable for IcacheLockAddrSpec {}
