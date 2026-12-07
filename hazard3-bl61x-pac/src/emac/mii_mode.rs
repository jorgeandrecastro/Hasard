#[doc = "Register `mii_mode` reader"]
pub type R = crate::R<MiiModeSpec>;
#[doc = "Register `mii_mode` writer"]
pub type W = crate::W<MiiModeSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "MII clock divider and premable enable\n\nYou can [`read`](crate::Reg::read) this register and get [`mii_mode::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mii_mode::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct MiiModeSpec;
impl crate::RegisterSpec for MiiModeSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mii_mode::R`](R) reader structure"]
impl crate::Readable for MiiModeSpec {}
#[doc = "`write(|w| ..)` method takes [`mii_mode::W`](W) writer structure"]
impl crate::Writable for MiiModeSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets mii_mode to value 0"]
impl crate::Resettable for MiiModeSpec {}
