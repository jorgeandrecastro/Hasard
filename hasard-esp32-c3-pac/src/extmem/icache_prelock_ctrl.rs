#[doc = "Register `ICACHE_PRELOCK_CTRL` reader"]
pub type R = crate::R<IcachePrelockCtrlSpec>;
#[doc = "Register `ICACHE_PRELOCK_CTRL` writer"]
pub type W = crate::W<IcachePrelockCtrlSpec>;
#[doc = "Field `ICACHE_PRELOCK_SCT0_EN` reader - The bit is used to enable the first section of prelock function."]
pub type IcachePrelockSct0EnR = crate::BitReader;
#[doc = "Field `ICACHE_PRELOCK_SCT0_EN` writer - The bit is used to enable the first section of prelock function."]
pub type IcachePrelockSct0EnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ICACHE_PRELOCK_SCT1_EN` reader - The bit is used to enable the second section of prelock function."]
pub type IcachePrelockSct1EnR = crate::BitReader;
#[doc = "Field `ICACHE_PRELOCK_SCT1_EN` writer - The bit is used to enable the second section of prelock function."]
pub type IcachePrelockSct1EnW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - The bit is used to enable the first section of prelock function."]
    #[inline(always)]
    pub fn icache_prelock_sct0_en(&self) -> IcachePrelockSct0EnR {
        IcachePrelockSct0EnR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - The bit is used to enable the second section of prelock function."]
    #[inline(always)]
    pub fn icache_prelock_sct1_en(&self) -> IcachePrelockSct1EnR {
        IcachePrelockSct1EnR::new(((self.bits >> 1) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - The bit is used to enable the first section of prelock function."]
    #[inline(always)]
    pub fn icache_prelock_sct0_en(&mut self) -> IcachePrelockSct0EnW<'_, IcachePrelockCtrlSpec> {
        IcachePrelockSct0EnW::new(self, 0)
    }
    #[doc = "Bit 1 - The bit is used to enable the second section of prelock function."]
    #[inline(always)]
    pub fn icache_prelock_sct1_en(&mut self) -> IcachePrelockSct1EnW<'_, IcachePrelockCtrlSpec> {
        IcachePrelockSct1EnW::new(self, 1)
    }
}
#[doc = "This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`icache_prelock_ctrl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`icache_prelock_ctrl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IcachePrelockCtrlSpec;
impl crate::RegisterSpec for IcachePrelockCtrlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`icache_prelock_ctrl::R`](R) reader structure"]
impl crate::Readable for IcachePrelockCtrlSpec {}
#[doc = "`write(|w| ..)` method takes [`icache_prelock_ctrl::W`](W) writer structure"]
impl crate::Writable for IcachePrelockCtrlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ICACHE_PRELOCK_CTRL to value 0"]
impl crate::Resettable for IcachePrelockCtrlSpec {}
