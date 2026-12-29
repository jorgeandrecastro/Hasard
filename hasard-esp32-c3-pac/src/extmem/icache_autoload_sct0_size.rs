#[doc = "Register `ICACHE_AUTOLOAD_SCT0_SIZE` reader"]
pub type R = crate::R<IcacheAutoloadSct0SizeSpec>;
#[doc = "Register `ICACHE_AUTOLOAD_SCT0_SIZE` writer"]
pub type W = crate::W<IcacheAutoloadSct0SizeSpec>;
#[doc = "Field `ICACHE_AUTOLOAD_SCT0_SIZE` reader - The bits are used to configure the length of the first section for autoload operation. It should be combined with icache_autoload_sct0_ena."]
pub type IcacheAutoloadSct0SizeR = crate::FieldReader<u32>;
#[doc = "Field `ICACHE_AUTOLOAD_SCT0_SIZE` writer - The bits are used to configure the length of the first section for autoload operation. It should be combined with icache_autoload_sct0_ena."]
pub type IcacheAutoloadSct0SizeW<'a, REG> = crate::FieldWriter<'a, REG, 27, u32>;
impl R {
    #[doc = "Bits 0:26 - The bits are used to configure the length of the first section for autoload operation. It should be combined with icache_autoload_sct0_ena."]
    #[inline(always)]
    pub fn icache_autoload_sct0_size(&self) -> IcacheAutoloadSct0SizeR {
        IcacheAutoloadSct0SizeR::new(self.bits & 0x07ff_ffff)
    }
}
impl W {
    #[doc = "Bits 0:26 - The bits are used to configure the length of the first section for autoload operation. It should be combined with icache_autoload_sct0_ena."]
    #[inline(always)]
    pub fn icache_autoload_sct0_size(&mut self) -> IcacheAutoloadSct0SizeW<'_, IcacheAutoloadSct0SizeSpec> {
        IcacheAutoloadSct0SizeW::new(self, 0)
    }
}
#[doc = "This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`icache_autoload_sct0_size::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`icache_autoload_sct0_size::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IcacheAutoloadSct0SizeSpec;
impl crate::RegisterSpec for IcacheAutoloadSct0SizeSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`icache_autoload_sct0_size::R`](R) reader structure"]
impl crate::Readable for IcacheAutoloadSct0SizeSpec {}
#[doc = "`write(|w| ..)` method takes [`icache_autoload_sct0_size::W`](W) writer structure"]
impl crate::Writable for IcacheAutoloadSct0SizeSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ICACHE_AUTOLOAD_SCT0_SIZE to value 0"]
impl crate::Resettable for IcacheAutoloadSct0SizeSpec {}
