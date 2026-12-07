#[doc = "Register `volume` reader"]
pub type R = crate::R<VolumeSpec>;
#[doc = "Register `volume` writer"]
pub type W = crate::W<VolumeSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "Volume control register\n\nYou can [`read`](crate::Reg::read) this register and get [`volume::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`volume::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct VolumeSpec;
impl crate::RegisterSpec for VolumeSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`volume::R`](R) reader structure"]
impl crate::Readable for VolumeSpec {}
#[doc = "`write(|w| ..)` method takes [`volume::W`](W) writer structure"]
impl crate::Writable for VolumeSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets volume to value 0"]
impl crate::Resettable for VolumeSpec {}
