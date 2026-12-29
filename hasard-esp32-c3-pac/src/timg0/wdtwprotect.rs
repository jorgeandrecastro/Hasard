#[doc = "Register `WDTWPROTECT` reader"]
pub type R = crate::R<WdtwprotectSpec>;
#[doc = "Register `WDTWPROTECT` writer"]
pub type W = crate::W<WdtwprotectSpec>;
#[doc = "Field `WDT_WKEY` reader - reg_wdt_wkey."]
pub type WdtWkeyR = crate::FieldReader<u32>;
#[doc = "Field `WDT_WKEY` writer - reg_wdt_wkey."]
pub type WdtWkeyW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - reg_wdt_wkey."]
    #[inline(always)]
    pub fn wdt_wkey(&self) -> WdtWkeyR {
        WdtWkeyR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - reg_wdt_wkey."]
    #[inline(always)]
    pub fn wdt_wkey(&mut self) -> WdtWkeyW<'_, WdtwprotectSpec> {
        WdtWkeyW::new(self, 0)
    }
}
#[doc = "TIMG_WDTWPROTECT_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`wdtwprotect::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wdtwprotect::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct WdtwprotectSpec;
impl crate::RegisterSpec for WdtwprotectSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`wdtwprotect::R`](R) reader structure"]
impl crate::Readable for WdtwprotectSpec {}
#[doc = "`write(|w| ..)` method takes [`wdtwprotect::W`](W) writer structure"]
impl crate::Writable for WdtwprotectSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets WDTWPROTECT to value 0x50d8_3aa1"]
impl crate::Resettable for WdtwprotectSpec {
    const RESET_VALUE: u32 = 0x50d8_3aa1;
}
