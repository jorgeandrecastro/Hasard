#[doc = "Register `wft0` reader"]
pub type R = crate::R<Wft0Spec>;
#[doc = "Register `wft0` writer"]
pub type W = crate::W<Wft0Spec>;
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
    pub fn wifi_trim(&mut self) -> WifiTrimW<'_, Wft0Spec> {
        WifiTrimW::new(self, 0)
    }
}
#[doc = "< FMC WiFi Trim register 0\n\nYou can [`read`](crate::Reg::read) this register and get [`wft0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wft0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Wft0Spec;
impl crate::RegisterSpec for Wft0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`wft0::R`](R) reader structure"]
impl crate::Readable for Wft0Spec {}
#[doc = "`write(|w| ..)` method takes [`wft0::W`](W) writer structure"]
impl crate::Writable for Wft0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets wft0 to value 0"]
impl crate::Resettable for Wft0Spec {}
