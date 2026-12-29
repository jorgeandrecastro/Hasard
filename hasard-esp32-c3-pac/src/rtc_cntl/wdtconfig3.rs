#[doc = "Register `WDTCONFIG3` reader"]
pub type R = crate::R<Wdtconfig3Spec>;
#[doc = "Register `WDTCONFIG3` writer"]
pub type W = crate::W<Wdtconfig3Spec>;
#[doc = "Field `WDT_STG2_HOLD` reader - the hold time of stage2"]
pub type WdtStg2HoldR = crate::FieldReader<u32>;
#[doc = "Field `WDT_STG2_HOLD` writer - the hold time of stage2"]
pub type WdtStg2HoldW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - the hold time of stage2"]
    #[inline(always)]
    pub fn wdt_stg2_hold(&self) -> WdtStg2HoldR {
        WdtStg2HoldR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - the hold time of stage2"]
    #[inline(always)]
    pub fn wdt_stg2_hold(&mut self) -> WdtStg2HoldW<'_, Wdtconfig3Spec> {
        WdtStg2HoldW::new(self, 0)
    }
}
#[doc = "rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`wdtconfig3::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wdtconfig3::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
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
#[doc = "`reset()` method sets WDTCONFIG3 to value 0x0fff"]
impl crate::Resettable for Wdtconfig3Spec {
    const RESET_VALUE: u32 = 0x0fff;
}
