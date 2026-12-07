#[doc = "Register `volume_0` reader"]
pub type R = crate::R<Volume0Spec>;
#[doc = "Register `volume_0` writer"]
pub type W = crate::W<Volume0Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "Volume control register 0\n\nYou can [`read`](crate::Reg::read) this register and get [`volume_0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`volume_0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Volume0Spec;
impl crate::RegisterSpec for Volume0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`volume_0::R`](R) reader structure"]
impl crate::Readable for Volume0Spec {}
#[doc = "`write(|w| ..)` method takes [`volume_0::W`](W) writer structure"]
impl crate::Writable for Volume0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets volume_0 to value 0"]
impl crate::Resettable for Volume0Spec {}
