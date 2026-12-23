#[doc = "Register `wft7` reader"]
pub type R = crate::R<Wft7Spec>;
#[doc = "Register `wft7` writer"]
pub type W = crate::W<Wft7Spec>;
#[doc = "Field `wifi_trim` reader - < WiFi trim"]
pub type WifiTrimR = crate::FieldReader<u32>;
#[doc = "Field `wifi_trim` writer - < WiFi trim"]
pub type WifiTrimW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - < WiFi trim"]
    #[inline(always)]
    pub fn wifi_trim(&self) -> WifiTrimR {
        WifiTrimR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - < WiFi trim"]
    #[inline(always)]
    pub fn wifi_trim(&mut self) -> WifiTrimW<'_, Wft7Spec> {
        WifiTrimW::new(self, 0)
    }
}
#[doc = "< FMC WiFi Trim register 7\n\nYou can [`read`](crate::Reg::read) this register and get [`wft7::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wft7::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Wft7Spec;
impl crate::RegisterSpec for Wft7Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`wft7::R`](R) reader structure"]
impl crate::Readable for Wft7Spec {}
#[doc = "`write(|w| ..)` method takes [`wft7::W`](W) writer structure"]
impl crate::Writable for Wft7Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets wft7 to value 0"]
impl crate::Resettable for Wft7Spec {}
