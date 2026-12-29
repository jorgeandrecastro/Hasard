#[doc = "Register `ICACHE_PRELOAD_CTRL` reader"]
pub type R = crate::R<IcachePreloadCtrlSpec>;
#[doc = "Register `ICACHE_PRELOAD_CTRL` writer"]
pub type W = crate::W<IcachePreloadCtrlSpec>;
#[doc = "Field `ICACHE_PRELOAD_ENA` reader - The bit is used to enable preload operation. It will be cleared by hardware after preload operation done."]
pub type IcachePreloadEnaR = crate::BitReader;
#[doc = "Field `ICACHE_PRELOAD_ENA` writer - The bit is used to enable preload operation. It will be cleared by hardware after preload operation done."]
pub type IcachePreloadEnaW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ICACHE_PRELOAD_DONE` reader - The bit is used to indicate preload operation is finished."]
pub type IcachePreloadDoneR = crate::BitReader;
#[doc = "Field `ICACHE_PRELOAD_ORDER` reader - The bit is used to configure the direction of preload operation. 1: descending, 0: ascending."]
pub type IcachePreloadOrderR = crate::BitReader;
#[doc = "Field `ICACHE_PRELOAD_ORDER` writer - The bit is used to configure the direction of preload operation. 1: descending, 0: ascending."]
pub type IcachePreloadOrderW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - The bit is used to enable preload operation. It will be cleared by hardware after preload operation done."]
    #[inline(always)]
    pub fn icache_preload_ena(&self) -> IcachePreloadEnaR {
        IcachePreloadEnaR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - The bit is used to indicate preload operation is finished."]
    #[inline(always)]
    pub fn icache_preload_done(&self) -> IcachePreloadDoneR {
        IcachePreloadDoneR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - The bit is used to configure the direction of preload operation. 1: descending, 0: ascending."]
    #[inline(always)]
    pub fn icache_preload_order(&self) -> IcachePreloadOrderR {
        IcachePreloadOrderR::new(((self.bits >> 2) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - The bit is used to enable preload operation. It will be cleared by hardware after preload operation done."]
    #[inline(always)]
    pub fn icache_preload_ena(&mut self) -> IcachePreloadEnaW<'_, IcachePreloadCtrlSpec> {
        IcachePreloadEnaW::new(self, 0)
    }
    #[doc = "Bit 2 - The bit is used to configure the direction of preload operation. 1: descending, 0: ascending."]
    #[inline(always)]
    pub fn icache_preload_order(&mut self) -> IcachePreloadOrderW<'_, IcachePreloadCtrlSpec> {
        IcachePreloadOrderW::new(self, 2)
    }
}
#[doc = "This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`icache_preload_ctrl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`icache_preload_ctrl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IcachePreloadCtrlSpec;
impl crate::RegisterSpec for IcachePreloadCtrlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`icache_preload_ctrl::R`](R) reader structure"]
impl crate::Readable for IcachePreloadCtrlSpec {}
#[doc = "`write(|w| ..)` method takes [`icache_preload_ctrl::W`](W) writer structure"]
impl crate::Writable for IcachePreloadCtrlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ICACHE_PRELOAD_CTRL to value 0x02"]
impl crate::Resettable for IcachePreloadCtrlSpec {
    const RESET_VALUE: u32 = 0x02;
}
