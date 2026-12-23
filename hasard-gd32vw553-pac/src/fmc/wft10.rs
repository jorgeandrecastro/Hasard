#[doc = "Register `wft10` reader"]
pub type R = crate::R<Wft10Spec>;
#[doc = "Register `wft10` writer"]
pub type W = crate::W<Wft10Spec>;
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
    pub fn wifi_trim(&mut self) -> WifiTrimW<'_, Wft10Spec> {
        WifiTrimW::new(self, 0)
    }
}
#[doc = "< FMC WiFi Trim register 10\n\nYou can [`read`](crate::Reg::read) this register and get [`wft10::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wft10::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Wft10Spec;
impl crate::RegisterSpec for Wft10Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`wft10::R`](R) reader structure"]
impl crate::Readable for Wft10Spec {}
#[doc = "`write(|w| ..)` method takes [`wft10::W`](W) writer structure"]
impl crate::Writable for Wft10Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets wft10 to value 0"]
impl crate::Resettable for Wft10Spec {}
