#[doc = "Register `ICACHE_TAG_POWER_CTRL` reader"]
pub type R = crate::R<IcacheTagPowerCtrlSpec>;
#[doc = "Register `ICACHE_TAG_POWER_CTRL` writer"]
pub type W = crate::W<IcacheTagPowerCtrlSpec>;
#[doc = "Field `ICACHE_TAG_MEM_FORCE_ON` reader - The bit is used to close clock gating of icache tag memory. 1: close gating, 0: open clock gating."]
pub type IcacheTagMemForceOnR = crate::BitReader;
#[doc = "Field `ICACHE_TAG_MEM_FORCE_ON` writer - The bit is used to close clock gating of icache tag memory. 1: close gating, 0: open clock gating."]
pub type IcacheTagMemForceOnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ICACHE_TAG_MEM_FORCE_PD` reader - The bit is used to power icache tag memory down, 0: follow rtc_lslp, 1: power down"]
pub type IcacheTagMemForcePdR = crate::BitReader;
#[doc = "Field `ICACHE_TAG_MEM_FORCE_PD` writer - The bit is used to power icache tag memory down, 0: follow rtc_lslp, 1: power down"]
pub type IcacheTagMemForcePdW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ICACHE_TAG_MEM_FORCE_PU` reader - The bit is used to power icache tag memory up, 0: follow rtc_lslp, 1: power up"]
pub type IcacheTagMemForcePuR = crate::BitReader;
#[doc = "Field `ICACHE_TAG_MEM_FORCE_PU` writer - The bit is used to power icache tag memory up, 0: follow rtc_lslp, 1: power up"]
pub type IcacheTagMemForcePuW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - The bit is used to close clock gating of icache tag memory. 1: close gating, 0: open clock gating."]
    #[inline(always)]
    pub fn icache_tag_mem_force_on(&self) -> IcacheTagMemForceOnR {
        IcacheTagMemForceOnR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - The bit is used to power icache tag memory down, 0: follow rtc_lslp, 1: power down"]
    #[inline(always)]
    pub fn icache_tag_mem_force_pd(&self) -> IcacheTagMemForcePdR {
        IcacheTagMemForcePdR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - The bit is used to power icache tag memory up, 0: follow rtc_lslp, 1: power up"]
    #[inline(always)]
    pub fn icache_tag_mem_force_pu(&self) -> IcacheTagMemForcePuR {
        IcacheTagMemForcePuR::new(((self.bits >> 2) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - The bit is used to close clock gating of icache tag memory. 1: close gating, 0: open clock gating."]
    #[inline(always)]
    pub fn icache_tag_mem_force_on(&mut self) -> IcacheTagMemForceOnW<'_, IcacheTagPowerCtrlSpec> {
        IcacheTagMemForceOnW::new(self, 0)
    }
    #[doc = "Bit 1 - The bit is used to power icache tag memory down, 0: follow rtc_lslp, 1: power down"]
    #[inline(always)]
    pub fn icache_tag_mem_force_pd(&mut self) -> IcacheTagMemForcePdW<'_, IcacheTagPowerCtrlSpec> {
        IcacheTagMemForcePdW::new(self, 1)
    }
    #[doc = "Bit 2 - The bit is used to power icache tag memory up, 0: follow rtc_lslp, 1: power up"]
    #[inline(always)]
    pub fn icache_tag_mem_force_pu(&mut self) -> IcacheTagMemForcePuW<'_, IcacheTagPowerCtrlSpec> {
        IcacheTagMemForcePuW::new(self, 2)
    }
}
#[doc = "This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`icache_tag_power_ctrl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`icache_tag_power_ctrl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IcacheTagPowerCtrlSpec;
impl crate::RegisterSpec for IcacheTagPowerCtrlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`icache_tag_power_ctrl::R`](R) reader structure"]
impl crate::Readable for IcacheTagPowerCtrlSpec {}
#[doc = "`write(|w| ..)` method takes [`icache_tag_power_ctrl::W`](W) writer structure"]
impl crate::Writable for IcacheTagPowerCtrlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ICACHE_TAG_POWER_CTRL to value 0x05"]
impl crate::Resettable for IcacheTagPowerCtrlSpec {
    const RESET_VALUE: u32 = 0x05;
}
