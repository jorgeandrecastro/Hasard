#[doc = "Register `REGCLK` reader"]
pub type R = crate::R<RegclkSpec>;
#[doc = "Register `REGCLK` writer"]
pub type W = crate::W<RegclkSpec>;
#[doc = "Field `WDT_CLK_IS_ACTIVE` reader - reg_wdt_clk_is_active."]
pub type WdtClkIsActiveR = crate::BitReader;
#[doc = "Field `WDT_CLK_IS_ACTIVE` writer - reg_wdt_clk_is_active."]
pub type WdtClkIsActiveW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `TIMER_CLK_IS_ACTIVE` reader - reg_timer_clk_is_active."]
pub type TimerClkIsActiveR = crate::BitReader;
#[doc = "Field `TIMER_CLK_IS_ACTIVE` writer - reg_timer_clk_is_active."]
pub type TimerClkIsActiveW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CLK_EN` reader - reg_clk_en."]
pub type ClkEnR = crate::BitReader;
#[doc = "Field `CLK_EN` writer - reg_clk_en."]
pub type ClkEnW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 29 - reg_wdt_clk_is_active."]
    #[inline(always)]
    pub fn wdt_clk_is_active(&self) -> WdtClkIsActiveR {
        WdtClkIsActiveR::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - reg_timer_clk_is_active."]
    #[inline(always)]
    pub fn timer_clk_is_active(&self) -> TimerClkIsActiveR {
        TimerClkIsActiveR::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - reg_clk_en."]
    #[inline(always)]
    pub fn clk_en(&self) -> ClkEnR {
        ClkEnR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 29 - reg_wdt_clk_is_active."]
    #[inline(always)]
    pub fn wdt_clk_is_active(&mut self) -> WdtClkIsActiveW<'_, RegclkSpec> {
        WdtClkIsActiveW::new(self, 29)
    }
    #[doc = "Bit 30 - reg_timer_clk_is_active."]
    #[inline(always)]
    pub fn timer_clk_is_active(&mut self) -> TimerClkIsActiveW<'_, RegclkSpec> {
        TimerClkIsActiveW::new(self, 30)
    }
    #[doc = "Bit 31 - reg_clk_en."]
    #[inline(always)]
    pub fn clk_en(&mut self) -> ClkEnW<'_, RegclkSpec> {
        ClkEnW::new(self, 31)
    }
}
#[doc = "TIMG_REGCLK_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`regclk::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`regclk::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RegclkSpec;
impl crate::RegisterSpec for RegclkSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`regclk::R`](R) reader structure"]
impl crate::Readable for RegclkSpec {}
#[doc = "`write(|w| ..)` method takes [`regclk::W`](W) writer structure"]
impl crate::Writable for RegclkSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets REGCLK to value 0x6000_0000"]
impl crate::Resettable for RegclkSpec {
    const RESET_VALUE: u32 = 0x6000_0000;
}
