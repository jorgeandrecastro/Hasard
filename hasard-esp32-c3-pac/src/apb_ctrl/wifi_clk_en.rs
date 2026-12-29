#[doc = "Register `WIFI_CLK_EN` reader"]
pub type R = crate::R<WifiClkEnSpec>;
#[doc = "Register `WIFI_CLK_EN` writer"]
pub type W = crate::W<WifiClkEnSpec>;
#[doc = "Field `WIFI_CLK_EN` reader - reg_wifi_clk_en"]
pub type WifiClkEnR = crate::FieldReader<u32>;
#[doc = "Field `WIFI_CLK_EN` writer - reg_wifi_clk_en"]
pub type WifiClkEnW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - reg_wifi_clk_en"]
    #[inline(always)]
    pub fn wifi_clk_en(&self) -> WifiClkEnR {
        WifiClkEnR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - reg_wifi_clk_en"]
    #[inline(always)]
    pub fn wifi_clk_en(&mut self) -> WifiClkEnW<'_, WifiClkEnSpec> {
        WifiClkEnW::new(self, 0)
    }
}
#[doc = "APB_CTRL_WIFI_CLK_EN_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`wifi_clk_en::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wifi_clk_en::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct WifiClkEnSpec;
impl crate::RegisterSpec for WifiClkEnSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`wifi_clk_en::R`](R) reader structure"]
impl crate::Readable for WifiClkEnSpec {}
#[doc = "`write(|w| ..)` method takes [`wifi_clk_en::W`](W) writer structure"]
impl crate::Writable for WifiClkEnSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets WIFI_CLK_EN to value 0xfffc_e030"]
impl crate::Resettable for WifiClkEnSpec {
    const RESET_VALUE: u32 = 0xfffc_e030;
}
