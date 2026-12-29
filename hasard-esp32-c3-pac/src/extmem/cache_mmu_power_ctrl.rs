#[doc = "Register `CACHE_MMU_POWER_CTRL` reader"]
pub type R = crate::R<CacheMmuPowerCtrlSpec>;
#[doc = "Register `CACHE_MMU_POWER_CTRL` writer"]
pub type W = crate::W<CacheMmuPowerCtrlSpec>;
#[doc = "Field `CACHE_MMU_MEM_FORCE_ON` reader - The bit is used to enable clock gating to save power when access mmu memory, 0: enable, 1: disable"]
pub type CacheMmuMemForceOnR = crate::BitReader;
#[doc = "Field `CACHE_MMU_MEM_FORCE_ON` writer - The bit is used to enable clock gating to save power when access mmu memory, 0: enable, 1: disable"]
pub type CacheMmuMemForceOnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CACHE_MMU_MEM_FORCE_PD` reader - The bit is used to power mmu memory down, 0: follow_rtc_lslp_pd, 1: power down"]
pub type CacheMmuMemForcePdR = crate::BitReader;
#[doc = "Field `CACHE_MMU_MEM_FORCE_PD` writer - The bit is used to power mmu memory down, 0: follow_rtc_lslp_pd, 1: power down"]
pub type CacheMmuMemForcePdW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CACHE_MMU_MEM_FORCE_PU` reader - The bit is used to power mmu memory down, 0: follow_rtc_lslp_pd, 1: power up"]
pub type CacheMmuMemForcePuR = crate::BitReader;
#[doc = "Field `CACHE_MMU_MEM_FORCE_PU` writer - The bit is used to power mmu memory down, 0: follow_rtc_lslp_pd, 1: power up"]
pub type CacheMmuMemForcePuW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - The bit is used to enable clock gating to save power when access mmu memory, 0: enable, 1: disable"]
    #[inline(always)]
    pub fn cache_mmu_mem_force_on(&self) -> CacheMmuMemForceOnR {
        CacheMmuMemForceOnR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - The bit is used to power mmu memory down, 0: follow_rtc_lslp_pd, 1: power down"]
    #[inline(always)]
    pub fn cache_mmu_mem_force_pd(&self) -> CacheMmuMemForcePdR {
        CacheMmuMemForcePdR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - The bit is used to power mmu memory down, 0: follow_rtc_lslp_pd, 1: power up"]
    #[inline(always)]
    pub fn cache_mmu_mem_force_pu(&self) -> CacheMmuMemForcePuR {
        CacheMmuMemForcePuR::new(((self.bits >> 2) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - The bit is used to enable clock gating to save power when access mmu memory, 0: enable, 1: disable"]
    #[inline(always)]
    pub fn cache_mmu_mem_force_on(&mut self) -> CacheMmuMemForceOnW<'_, CacheMmuPowerCtrlSpec> {
        CacheMmuMemForceOnW::new(self, 0)
    }
    #[doc = "Bit 1 - The bit is used to power mmu memory down, 0: follow_rtc_lslp_pd, 1: power down"]
    #[inline(always)]
    pub fn cache_mmu_mem_force_pd(&mut self) -> CacheMmuMemForcePdW<'_, CacheMmuPowerCtrlSpec> {
        CacheMmuMemForcePdW::new(self, 1)
    }
    #[doc = "Bit 2 - The bit is used to power mmu memory down, 0: follow_rtc_lslp_pd, 1: power up"]
    #[inline(always)]
    pub fn cache_mmu_mem_force_pu(&mut self) -> CacheMmuMemForcePuW<'_, CacheMmuPowerCtrlSpec> {
        CacheMmuMemForcePuW::new(self, 2)
    }
}
#[doc = "This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`cache_mmu_power_ctrl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cache_mmu_power_ctrl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CacheMmuPowerCtrlSpec;
impl crate::RegisterSpec for CacheMmuPowerCtrlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cache_mmu_power_ctrl::R`](R) reader structure"]
impl crate::Readable for CacheMmuPowerCtrlSpec {}
#[doc = "`write(|w| ..)` method takes [`cache_mmu_power_ctrl::W`](W) writer structure"]
impl crate::Writable for CacheMmuPowerCtrlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CACHE_MMU_POWER_CTRL to value 0x05"]
impl crate::Resettable for CacheMmuPowerCtrlSpec {
    const RESET_VALUE: u32 = 0x05;
}
