#[doc = "Register `wft1` reader"]
pub type R = crate::R<Wft1Spec>;
#[doc = "Register `wft1` writer"]
pub type W = crate::W<Wft1Spec>;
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
    pub fn wifi_trim(&mut self) -> WifiTrimW<'_, Wft1Spec> {
        WifiTrimW::new(self, 0)
    }
}
#[doc = "< FMC WiFi Trim register 1\n\nYou can [`read`](crate::Reg::read) this register and get [`wft1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wft1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Wft1Spec;
impl crate::RegisterSpec for Wft1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`wft1::R`](R) reader structure"]
impl crate::Readable for Wft1Spec {}
#[doc = "`write(|w| ..)` method takes [`wft1::W`](W) writer structure"]
impl crate::Writable for Wft1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets wft1 to value 0"]
impl crate::Resettable for Wft1Spec {}
