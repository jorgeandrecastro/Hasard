#[doc = "Register `XTAL32K_CLK_FACTOR` reader"]
pub type R = crate::R<Xtal32kClkFactorSpec>;
#[doc = "Register `XTAL32K_CLK_FACTOR` writer"]
pub type W = crate::W<Xtal32kClkFactorSpec>;
#[doc = "Field `XTAL32K_CLK_FACTOR` reader - xtal 32k watch dog backup clock factor"]
pub type Xtal32kClkFactorR = crate::FieldReader<u32>;
#[doc = "Field `XTAL32K_CLK_FACTOR` writer - xtal 32k watch dog backup clock factor"]
pub type Xtal32kClkFactorW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - xtal 32k watch dog backup clock factor"]
    #[inline(always)]
    pub fn xtal32k_clk_factor(&self) -> Xtal32kClkFactorR {
        Xtal32kClkFactorR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - xtal 32k watch dog backup clock factor"]
    #[inline(always)]
    pub fn xtal32k_clk_factor(&mut self) -> Xtal32kClkFactorW<'_, Xtal32kClkFactorSpec> {
        Xtal32kClkFactorW::new(self, 0)
    }
}
#[doc = "rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`xtal32k_clk_factor::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`xtal32k_clk_factor::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Xtal32kClkFactorSpec;
impl crate::RegisterSpec for Xtal32kClkFactorSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`xtal32k_clk_factor::R`](R) reader structure"]
impl crate::Readable for Xtal32kClkFactorSpec {}
#[doc = "`write(|w| ..)` method takes [`xtal32k_clk_factor::W`](W) writer structure"]
impl crate::Writable for Xtal32kClkFactorSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets XTAL32K_CLK_FACTOR to value 0"]
impl crate::Resettable for Xtal32kClkFactorSpec {}
