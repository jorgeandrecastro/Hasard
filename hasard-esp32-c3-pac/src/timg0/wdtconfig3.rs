#[doc = "Register `WDTCONFIG3` reader"]
pub type R = crate::R<Wdtconfig3Spec>;
#[doc = "Register `WDTCONFIG3` writer"]
pub type W = crate::W<Wdtconfig3Spec>;
#[doc = "Field `WDT_STG1_HOLD` reader - reg_wdt_stg1_hold."]
pub type WdtStg1HoldR = crate::FieldReader<u32>;
#[doc = "Field `WDT_STG1_HOLD` writer - reg_wdt_stg1_hold."]
pub type WdtStg1HoldW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - reg_wdt_stg1_hold."]
    #[inline(always)]
    pub fn wdt_stg1_hold(&self) -> WdtStg1HoldR {
        WdtStg1HoldR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - reg_wdt_stg1_hold."]
    #[inline(always)]
    pub fn wdt_stg1_hold(&mut self) -> WdtStg1HoldW<'_, Wdtconfig3Spec> {
        WdtStg1HoldW::new(self, 0)
    }
}
#[doc = "TIMG_WDTCONFIG3_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`wdtconfig3::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wdtconfig3::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Wdtconfig3Spec;
impl crate::RegisterSpec for Wdtconfig3Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`wdtconfig3::R`](R) reader structure"]
impl crate::Readable for Wdtconfig3Spec {}
#[doc = "`write(|w| ..)` method takes [`wdtconfig3::W`](W) writer structure"]
impl crate::Writable for Wdtconfig3Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets WDTCONFIG3 to value 0x07ff_ffff"]
impl crate::Resettable for Wdtconfig3Spec {
    const RESET_VALUE: u32 = 0x07ff_ffff;
}
