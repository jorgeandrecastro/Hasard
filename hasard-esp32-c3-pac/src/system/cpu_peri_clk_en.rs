#[doc = "Register `CPU_PERI_CLK_EN` reader"]
pub type R = crate::R<CpuPeriClkEnSpec>;
#[doc = "Register `CPU_PERI_CLK_EN` writer"]
pub type W = crate::W<CpuPeriClkEnSpec>;
#[doc = "Field `CLK_EN_ASSIST_DEBUG` reader - reg_clk_en_assist_debug"]
pub type ClkEnAssistDebugR = crate::BitReader;
#[doc = "Field `CLK_EN_ASSIST_DEBUG` writer - reg_clk_en_assist_debug"]
pub type ClkEnAssistDebugW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CLK_EN_DEDICATED_GPIO` reader - reg_clk_en_dedicated_gpio"]
pub type ClkEnDedicatedGpioR = crate::BitReader;
#[doc = "Field `CLK_EN_DEDICATED_GPIO` writer - reg_clk_en_dedicated_gpio"]
pub type ClkEnDedicatedGpioW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 6 - reg_clk_en_assist_debug"]
    #[inline(always)]
    pub fn clk_en_assist_debug(&self) -> ClkEnAssistDebugR {
        ClkEnAssistDebugR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - reg_clk_en_dedicated_gpio"]
    #[inline(always)]
    pub fn clk_en_dedicated_gpio(&self) -> ClkEnDedicatedGpioR {
        ClkEnDedicatedGpioR::new(((self.bits >> 7) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 6 - reg_clk_en_assist_debug"]
    #[inline(always)]
    pub fn clk_en_assist_debug(&mut self) -> ClkEnAssistDebugW<'_, CpuPeriClkEnSpec> {
        ClkEnAssistDebugW::new(self, 6)
    }
    #[doc = "Bit 7 - reg_clk_en_dedicated_gpio"]
    #[inline(always)]
    pub fn clk_en_dedicated_gpio(&mut self) -> ClkEnDedicatedGpioW<'_, CpuPeriClkEnSpec> {
        ClkEnDedicatedGpioW::new(self, 7)
    }
}
#[doc = "cpu_peripheral clock gating register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_peri_clk_en::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_peri_clk_en::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CpuPeriClkEnSpec;
impl crate::RegisterSpec for CpuPeriClkEnSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cpu_peri_clk_en::R`](R) reader structure"]
impl crate::Readable for CpuPeriClkEnSpec {}
#[doc = "`write(|w| ..)` method takes [`cpu_peri_clk_en::W`](W) writer structure"]
impl crate::Writable for CpuPeriClkEnSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CPU_PERI_CLK_EN to value 0"]
impl crate::Resettable for CpuPeriClkEnSpec {}
