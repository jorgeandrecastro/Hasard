#[doc = "Register `volume_1` reader"]
pub type R = crate::R<Volume1Spec>;
#[doc = "Register `volume_1` writer"]
pub type W = crate::W<Volume1Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "Volume control register 1\n\nYou can [`read`](crate::Reg::read) this register and get [`volume_1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`volume_1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Volume1Spec;
impl crate::RegisterSpec for Volume1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`volume_1::R`](R) reader structure"]
impl crate::Readable for Volume1Spec {}
#[doc = "`write(|w| ..)` method takes [`volume_1::W`](W) writer structure"]
impl crate::Writable for Volume1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets volume_1 to value 0"]
impl crate::Resettable for Volume1Spec {}
