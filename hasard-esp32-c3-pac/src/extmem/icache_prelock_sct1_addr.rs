#[doc = "Register `ICACHE_PRELOCK_SCT1_ADDR` reader"]
pub type R = crate::R<IcachePrelockSct1AddrSpec>;
#[doc = "Register `ICACHE_PRELOCK_SCT1_ADDR` writer"]
pub type W = crate::W<IcachePrelockSct1AddrSpec>;
#[doc = "Field `ICACHE_PRELOCK_SCT1_ADDR` reader - The bits are used to configure the second start virtual address of data prelock, which is combined with ICACHE_PRELOCK_SCT1_SIZE_REG"]
pub type IcachePrelockSct1AddrR = crate::FieldReader<u32>;
#[doc = "Field `ICACHE_PRELOCK_SCT1_ADDR` writer - The bits are used to configure the second start virtual address of data prelock, which is combined with ICACHE_PRELOCK_SCT1_SIZE_REG"]
pub type IcachePrelockSct1AddrW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - The bits are used to configure the second start virtual address of data prelock, which is combined with ICACHE_PRELOCK_SCT1_SIZE_REG"]
    #[inline(always)]
    pub fn icache_prelock_sct1_addr(&self) -> IcachePrelockSct1AddrR {
        IcachePrelockSct1AddrR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - The bits are used to configure the second start virtual address of data prelock, which is combined with ICACHE_PRELOCK_SCT1_SIZE_REG"]
    #[inline(always)]
    pub fn icache_prelock_sct1_addr(&mut self) -> IcachePrelockSct1AddrW<'_, IcachePrelockSct1AddrSpec> {
        IcachePrelockSct1AddrW::new(self, 0)
    }
}
#[doc = "This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`icache_prelock_sct1_addr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`icache_prelock_sct1_addr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IcachePrelockSct1AddrSpec;
impl crate::RegisterSpec for IcachePrelockSct1AddrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`icache_prelock_sct1_addr::R`](R) reader structure"]
impl crate::Readable for IcachePrelockSct1AddrSpec {}
#[doc = "`write(|w| ..)` method takes [`icache_prelock_sct1_addr::W`](W) writer structure"]
impl crate::Writable for IcachePrelockSct1AddrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ICACHE_PRELOCK_SCT1_ADDR to value 0"]
impl crate::Resettable for IcachePrelockSct1AddrSpec {}
