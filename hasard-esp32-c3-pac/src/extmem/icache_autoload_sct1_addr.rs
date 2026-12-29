#[doc = "Register `ICACHE_AUTOLOAD_SCT1_ADDR` reader"]
pub type R = crate::R<IcacheAutoloadSct1AddrSpec>;
#[doc = "Register `ICACHE_AUTOLOAD_SCT1_ADDR` writer"]
pub type W = crate::W<IcacheAutoloadSct1AddrSpec>;
#[doc = "Field `ICACHE_AUTOLOAD_SCT1_ADDR` reader - The bits are used to configure the start virtual address of the second section for autoload operation. It should be combined with icache_autoload_sct1_ena."]
pub type IcacheAutoloadSct1AddrR = crate::FieldReader<u32>;
#[doc = "Field `ICACHE_AUTOLOAD_SCT1_ADDR` writer - The bits are used to configure the start virtual address of the second section for autoload operation. It should be combined with icache_autoload_sct1_ena."]
pub type IcacheAutoloadSct1AddrW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - The bits are used to configure the start virtual address of the second section for autoload operation. It should be combined with icache_autoload_sct1_ena."]
    #[inline(always)]
    pub fn icache_autoload_sct1_addr(&self) -> IcacheAutoloadSct1AddrR {
        IcacheAutoloadSct1AddrR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - The bits are used to configure the start virtual address of the second section for autoload operation. It should be combined with icache_autoload_sct1_ena."]
    #[inline(always)]
    pub fn icache_autoload_sct1_addr(&mut self) -> IcacheAutoloadSct1AddrW<'_, IcacheAutoloadSct1AddrSpec> {
        IcacheAutoloadSct1AddrW::new(self, 0)
    }
}
#[doc = "This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`icache_autoload_sct1_addr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`icache_autoload_sct1_addr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IcacheAutoloadSct1AddrSpec;
impl crate::RegisterSpec for IcacheAutoloadSct1AddrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`icache_autoload_sct1_addr::R`](R) reader structure"]
impl crate::Readable for IcacheAutoloadSct1AddrSpec {}
#[doc = "`write(|w| ..)` method takes [`icache_autoload_sct1_addr::W`](W) writer structure"]
impl crate::Writable for IcacheAutoloadSct1AddrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ICACHE_AUTOLOAD_SCT1_ADDR to value 0"]
impl crate::Resettable for IcacheAutoloadSct1AddrSpec {}
