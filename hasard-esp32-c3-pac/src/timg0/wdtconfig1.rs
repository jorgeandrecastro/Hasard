#[doc = "Register `WDTCONFIG1` reader"]
pub type R = crate::R<Wdtconfig1Spec>;
#[doc = "Register `WDTCONFIG1` writer"]
pub type W = crate::W<Wdtconfig1Spec>;
#[doc = "Field `WDT_DIVCNT_RST` writer - reg_wdt_divcnt_rst."]
pub type WdtDivcntRstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `WDT_CLK_PRESCALE` reader - reg_wdt_clk_prescale."]
pub type WdtClkPrescaleR = crate::FieldReader<u16>;
#[doc = "Field `WDT_CLK_PRESCALE` writer - reg_wdt_clk_prescale."]
pub type WdtClkPrescaleW<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
impl R {
    #[doc = "Bits 16:31 - reg_wdt_clk_prescale."]
    #[inline(always)]
    pub fn wdt_clk_prescale(&self) -> WdtClkPrescaleR {
        WdtClkPrescaleR::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bit 0 - reg_wdt_divcnt_rst."]
    #[inline(always)]
    pub fn wdt_divcnt_rst(&mut self) -> WdtDivcntRstW<'_, Wdtconfig1Spec> {
        WdtDivcntRstW::new(self, 0)
    }
    #[doc = "Bits 16:31 - reg_wdt_clk_prescale."]
    #[inline(always)]
    pub fn wdt_clk_prescale(&mut self) -> WdtClkPrescaleW<'_, Wdtconfig1Spec> {
        WdtClkPrescaleW::new(self, 16)
    }
}
#[doc = "TIMG_WDTCONFIG1_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`wdtconfig1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wdtconfig1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Wdtconfig1Spec;
impl crate::RegisterSpec for Wdtconfig1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`wdtconfig1::R`](R) reader structure"]
impl crate::Readable for Wdtconfig1Spec {}
#[doc = "`write(|w| ..)` method takes [`wdtconfig1::W`](W) writer structure"]
impl crate::Writable for Wdtconfig1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets WDTCONFIG1 to value 0x0001_0000"]
impl crate::Resettable for Wdtconfig1Spec {
    const RESET_VALUE: u32 = 0x0001_0000;
}
