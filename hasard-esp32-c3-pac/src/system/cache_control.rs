#[doc = "Register `CACHE_CONTROL` reader"]
pub type R = crate::R<CacheControlSpec>;
#[doc = "Register `CACHE_CONTROL` writer"]
pub type W = crate::W<CacheControlSpec>;
#[doc = "Field `ICACHE_CLK_ON` reader - reg_icache_clk_on"]
pub type IcacheClkOnR = crate::BitReader;
#[doc = "Field `ICACHE_CLK_ON` writer - reg_icache_clk_on"]
pub type IcacheClkOnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ICACHE_RESET` reader - reg_icache_reset"]
pub type IcacheResetR = crate::BitReader;
#[doc = "Field `ICACHE_RESET` writer - reg_icache_reset"]
pub type IcacheResetW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `DCACHE_CLK_ON` reader - reg_dcache_clk_on"]
pub type DcacheClkOnR = crate::BitReader;
#[doc = "Field `DCACHE_CLK_ON` writer - reg_dcache_clk_on"]
pub type DcacheClkOnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `DCACHE_RESET` reader - reg_dcache_reset"]
pub type DcacheResetR = crate::BitReader;
#[doc = "Field `DCACHE_RESET` writer - reg_dcache_reset"]
pub type DcacheResetW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - reg_icache_clk_on"]
    #[inline(always)]
    pub fn icache_clk_on(&self) -> IcacheClkOnR {
        IcacheClkOnR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - reg_icache_reset"]
    #[inline(always)]
    pub fn icache_reset(&self) -> IcacheResetR {
        IcacheResetR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - reg_dcache_clk_on"]
    #[inline(always)]
    pub fn dcache_clk_on(&self) -> DcacheClkOnR {
        DcacheClkOnR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - reg_dcache_reset"]
    #[inline(always)]
    pub fn dcache_reset(&self) -> DcacheResetR {
        DcacheResetR::new(((self.bits >> 3) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - reg_icache_clk_on"]
    #[inline(always)]
    pub fn icache_clk_on(&mut self) -> IcacheClkOnW<'_, CacheControlSpec> {
        IcacheClkOnW::new(self, 0)
    }
    #[doc = "Bit 1 - reg_icache_reset"]
    #[inline(always)]
    pub fn icache_reset(&mut self) -> IcacheResetW<'_, CacheControlSpec> {
        IcacheResetW::new(self, 1)
    }
    #[doc = "Bit 2 - reg_dcache_clk_on"]
    #[inline(always)]
    pub fn dcache_clk_on(&mut self) -> DcacheClkOnW<'_, CacheControlSpec> {
        DcacheClkOnW::new(self, 2)
    }
    #[doc = "Bit 3 - reg_dcache_reset"]
    #[inline(always)]
    pub fn dcache_reset(&mut self) -> DcacheResetW<'_, CacheControlSpec> {
        DcacheResetW::new(self, 3)
    }
}
#[doc = "cache control register\n\nYou can [`read`](crate::Reg::read) this register and get [`cache_control::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cache_control::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CacheControlSpec;
impl crate::RegisterSpec for CacheControlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cache_control::R`](R) reader structure"]
impl crate::Readable for CacheControlSpec {}
#[doc = "`write(|w| ..)` method takes [`cache_control::W`](W) writer structure"]
impl crate::Writable for CacheControlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CACHE_CONTROL to value 0x05"]
impl crate::Resettable for CacheControlSpec {
    const RESET_VALUE: u32 = 0x05;
}
