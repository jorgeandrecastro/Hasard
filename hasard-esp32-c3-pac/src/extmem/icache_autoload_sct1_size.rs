#[doc = "Register `ICACHE_AUTOLOAD_SCT1_SIZE` reader"]
pub type R = crate::R<IcacheAutoloadSct1SizeSpec>;
#[doc = "Register `ICACHE_AUTOLOAD_SCT1_SIZE` writer"]
pub type W = crate::W<IcacheAutoloadSct1SizeSpec>;
#[doc = "Field `ICACHE_AUTOLOAD_SCT1_SIZE` reader - The bits are used to configure the length of the second section for autoload operation. It should be combined with icache_autoload_sct1_ena."]
pub type IcacheAutoloadSct1SizeR = crate::FieldReader<u32>;
#[doc = "Field `ICACHE_AUTOLOAD_SCT1_SIZE` writer - The bits are used to configure the length of the second section for autoload operation. It should be combined with icache_autoload_sct1_ena."]
pub type IcacheAutoloadSct1SizeW<'a, REG> = crate::FieldWriter<'a, REG, 27, u32>;
impl R {
    #[doc = "Bits 0:26 - The bits are used to configure the length of the second section for autoload operation. It should be combined with icache_autoload_sct1_ena."]
    #[inline(always)]
    pub fn icache_autoload_sct1_size(&self) -> IcacheAutoloadSct1SizeR {
        IcacheAutoloadSct1SizeR::new(self.bits & 0x07ff_ffff)
    }
}
impl W {
    #[doc = "Bits 0:26 - The bits are used to configure the length of the second section for autoload operation. It should be combined with icache_autoload_sct1_ena."]
    #[inline(always)]
    pub fn icache_autoload_sct1_size(&mut self) -> IcacheAutoloadSct1SizeW<'_, IcacheAutoloadSct1SizeSpec> {
        IcacheAutoloadSct1SizeW::new(self, 0)
    }
}
#[doc = "This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`icache_autoload_sct1_size::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`icache_autoload_sct1_size::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IcacheAutoloadSct1SizeSpec;
impl crate::RegisterSpec for IcacheAutoloadSct1SizeSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`icache_autoload_sct1_size::R`](R) reader structure"]
impl crate::Readable for IcacheAutoloadSct1SizeSpec {}
#[doc = "`write(|w| ..)` method takes [`icache_autoload_sct1_size::W`](W) writer structure"]
impl crate::Writable for IcacheAutoloadSct1SizeSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ICACHE_AUTOLOAD_SCT1_SIZE to value 0"]
impl crate::Resettable for IcacheAutoloadSct1SizeSpec {}
