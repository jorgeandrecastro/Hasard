#[doc = "Register `WDTCONFIG2` reader"]
pub type R = crate::R<Wdtconfig2Spec>;
#[doc = "Register `WDTCONFIG2` writer"]
pub type W = crate::W<Wdtconfig2Spec>;
#[doc = "Field `WDT_STG0_HOLD` reader - reg_wdt_stg0_hold."]
pub type WdtStg0HoldR = crate::FieldReader<u32>;
#[doc = "Field `WDT_STG0_HOLD` writer - reg_wdt_stg0_hold."]
pub type WdtStg0HoldW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - reg_wdt_stg0_hold."]
    #[inline(always)]
    pub fn wdt_stg0_hold(&self) -> WdtStg0HoldR {
        WdtStg0HoldR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - reg_wdt_stg0_hold."]
    #[inline(always)]
    pub fn wdt_stg0_hold(&mut self) -> WdtStg0HoldW<'_, Wdtconfig2Spec> {
        WdtStg0HoldW::new(self, 0)
    }
}
#[doc = "TIMG_WDTCONFIG2_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`wdtconfig2::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wdtconfig2::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Wdtconfig2Spec;
impl crate::RegisterSpec for Wdtconfig2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`wdtconfig2::R`](R) reader structure"]
impl crate::Readable for Wdtconfig2Spec {}
#[doc = "`write(|w| ..)` method takes [`wdtconfig2::W`](W) writer structure"]
impl crate::Writable for Wdtconfig2Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets WDTCONFIG2 to value 0x018c_ba80"]
impl crate::Resettable for Wdtconfig2Spec {
    const RESET_VALUE: u32 = 0x018c_ba80;
}
