#[doc = "Register `gauge` reader"]
pub type R = crate::R<GaugeSpec>;
#[doc = "Register `gauge` writer"]
pub type W = crate::W<GaugeSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "gauge register\n\nYou can [`read`](crate::Reg::read) this register and get [`gauge::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gauge::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GaugeSpec;
impl crate::RegisterSpec for GaugeSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gauge::R`](R) reader structure"]
impl crate::Readable for GaugeSpec {}
#[doc = "`write(|w| ..)` method takes [`gauge::W`](W) writer structure"]
impl crate::Writable for GaugeSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gauge to value 0"]
impl crate::Resettable for GaugeSpec {}
