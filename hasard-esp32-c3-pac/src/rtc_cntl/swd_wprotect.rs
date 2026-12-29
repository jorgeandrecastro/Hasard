#[doc = "Register `SWD_WPROTECT` reader"]
pub type R = crate::R<SwdWprotectSpec>;
#[doc = "Register `SWD_WPROTECT` writer"]
pub type W = crate::W<SwdWprotectSpec>;
#[doc = "Field `SWD_WKEY` reader - the key of super wdt"]
pub type SwdWkeyR = crate::FieldReader<u32>;
#[doc = "Field `SWD_WKEY` writer - the key of super wdt"]
pub type SwdWkeyW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - the key of super wdt"]
    #[inline(always)]
    pub fn swd_wkey(&self) -> SwdWkeyR {
        SwdWkeyR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - the key of super wdt"]
    #[inline(always)]
    pub fn swd_wkey(&mut self) -> SwdWkeyW<'_, SwdWprotectSpec> {
        SwdWkeyW::new(self, 0)
    }
}
#[doc = "rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`swd_wprotect::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`swd_wprotect::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SwdWprotectSpec;
impl crate::RegisterSpec for SwdWprotectSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`swd_wprotect::R`](R) reader structure"]
impl crate::Readable for SwdWprotectSpec {}
#[doc = "`write(|w| ..)` method takes [`swd_wprotect::W`](W) writer structure"]
impl crate::Writable for SwdWprotectSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets SWD_WPROTECT to value 0"]
impl crate::Resettable for SwdWprotectSpec {}
