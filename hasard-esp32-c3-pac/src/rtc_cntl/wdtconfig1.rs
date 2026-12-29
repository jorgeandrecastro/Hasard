#[doc = "Register `WDTCONFIG1` reader"]
pub type R = crate::R<Wdtconfig1Spec>;
#[doc = "Register `WDTCONFIG1` writer"]
pub type W = crate::W<Wdtconfig1Spec>;
#[doc = "Field `WDT_STG0_HOLD` reader - the hold time of stage0"]
pub type WdtStg0HoldR = crate::FieldReader<u32>;
#[doc = "Field `WDT_STG0_HOLD` writer - the hold time of stage0"]
pub type WdtStg0HoldW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - the hold time of stage0"]
    #[inline(always)]
    pub fn wdt_stg0_hold(&self) -> WdtStg0HoldR {
        WdtStg0HoldR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - the hold time of stage0"]
    #[inline(always)]
    pub fn wdt_stg0_hold(&mut self) -> WdtStg0HoldW<'_, Wdtconfig1Spec> {
        WdtStg0HoldW::new(self, 0)
    }
}
#[doc = "rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`wdtconfig1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wdtconfig1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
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
#[doc = "`reset()` method sets WDTCONFIG1 to value 0x0003_0d40"]
impl crate::Resettable for Wdtconfig1Spec {
    const RESET_VALUE: u32 = 0x0003_0d40;
}
