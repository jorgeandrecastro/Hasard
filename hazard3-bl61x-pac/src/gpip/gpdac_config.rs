#[doc = "Register `gpdac_config` reader"]
pub type R = crate::R<GpdacConfigSpec>;
#[doc = "Register `gpdac_config` writer"]
pub type W = crate::W<GpdacConfigSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "Generic Digital-to-Analog Converter register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpdac_config::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpdac_config::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpdacConfigSpec;
impl crate::RegisterSpec for GpdacConfigSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpdac_config::R`](R) reader structure"]
impl crate::Readable for GpdacConfigSpec {}
#[doc = "`write(|w| ..)` method takes [`gpdac_config::W`](W) writer structure"]
impl crate::Writable for GpdacConfigSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpdac_config to value 0"]
impl crate::Resettable for GpdacConfigSpec {}
