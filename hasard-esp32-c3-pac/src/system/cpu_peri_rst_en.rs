#[doc = "Register `CPU_PERI_RST_EN` reader"]
pub type R = crate::R<CpuPeriRstEnSpec>;
#[doc = "Register `CPU_PERI_RST_EN` writer"]
pub type W = crate::W<CpuPeriRstEnSpec>;
#[doc = "Field `RST_EN_ASSIST_DEBUG` reader - reg_rst_en_assist_debug"]
pub type RstEnAssistDebugR = crate::BitReader;
#[doc = "Field `RST_EN_ASSIST_DEBUG` writer - reg_rst_en_assist_debug"]
pub type RstEnAssistDebugW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RST_EN_DEDICATED_GPIO` reader - reg_rst_en_dedicated_gpio"]
pub type RstEnDedicatedGpioR = crate::BitReader;
#[doc = "Field `RST_EN_DEDICATED_GPIO` writer - reg_rst_en_dedicated_gpio"]
pub type RstEnDedicatedGpioW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 6 - reg_rst_en_assist_debug"]
    #[inline(always)]
    pub fn rst_en_assist_debug(&self) -> RstEnAssistDebugR {
        RstEnAssistDebugR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - reg_rst_en_dedicated_gpio"]
    #[inline(always)]
    pub fn rst_en_dedicated_gpio(&self) -> RstEnDedicatedGpioR {
        RstEnDedicatedGpioR::new(((self.bits >> 7) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 6 - reg_rst_en_assist_debug"]
    #[inline(always)]
    pub fn rst_en_assist_debug(&mut self) -> RstEnAssistDebugW<'_, CpuPeriRstEnSpec> {
        RstEnAssistDebugW::new(self, 6)
    }
    #[doc = "Bit 7 - reg_rst_en_dedicated_gpio"]
    #[inline(always)]
    pub fn rst_en_dedicated_gpio(&mut self) -> RstEnDedicatedGpioW<'_, CpuPeriRstEnSpec> {
        RstEnDedicatedGpioW::new(self, 7)
    }
}
#[doc = "cpu_peripheral reset register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_peri_rst_en::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_peri_rst_en::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CpuPeriRstEnSpec;
impl crate::RegisterSpec for CpuPeriRstEnSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cpu_peri_rst_en::R`](R) reader structure"]
impl crate::Readable for CpuPeriRstEnSpec {}
#[doc = "`write(|w| ..)` method takes [`cpu_peri_rst_en::W`](W) writer structure"]
impl crate::Writable for CpuPeriRstEnSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CPU_PERI_RST_EN to value 0xc0"]
impl crate::Resettable for CpuPeriRstEnSpec {
    const RESET_VALUE: u32 = 0xc0;
}
