#[doc = "Register `WDTCONFIG4` reader"]
pub type R = crate::R<Wdtconfig4Spec>;
#[doc = "Register `WDTCONFIG4` writer"]
pub type W = crate::W<Wdtconfig4Spec>;
#[doc = "Field `WDT_STG3_HOLD` reader - the hold time of stage3"]
pub type WdtStg3HoldR = crate::FieldReader<u32>;
#[doc = "Field `WDT_STG3_HOLD` writer - the hold time of stage3"]
pub type WdtStg3HoldW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - the hold time of stage3"]
    #[inline(always)]
    pub fn wdt_stg3_hold(&self) -> WdtStg3HoldR {
        WdtStg3HoldR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - the hold time of stage3"]
    #[inline(always)]
    pub fn wdt_stg3_hold(&mut self) -> WdtStg3HoldW<'_, Wdtconfig4Spec> {
        WdtStg3HoldW::new(self, 0)
    }
}
#[doc = "rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`wdtconfig4::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wdtconfig4::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Wdtconfig4Spec;
impl crate::RegisterSpec for Wdtconfig4Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`wdtconfig4::R`](R) reader structure"]
impl crate::Readable for Wdtconfig4Spec {}
#[doc = "`write(|w| ..)` method takes [`wdtconfig4::W`](W) writer structure"]
impl crate::Writable for Wdtconfig4Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets WDTCONFIG4 to value 0x0fff"]
impl crate::Resettable for Wdtconfig4Spec {
    const RESET_VALUE: u32 = 0x0fff;
}
