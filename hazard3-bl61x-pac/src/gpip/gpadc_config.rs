#[doc = "Register `gpadc_config` reader"]
pub type R = crate::R<GpadcConfigSpec>;
#[doc = "Register `gpadc_config` writer"]
pub type W = crate::W<GpadcConfigSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "Generic Analog-to-Digital Converter register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpadc_config::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpadc_config::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpadcConfigSpec;
impl crate::RegisterSpec for GpadcConfigSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpadc_config::R`](R) reader structure"]
impl crate::Readable for GpadcConfigSpec {}
#[doc = "`write(|w| ..)` method takes [`gpadc_config::W`](W) writer structure"]
impl crate::Writable for GpadcConfigSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpadc_config to value 0"]
impl crate::Resettable for GpadcConfigSpec {}
