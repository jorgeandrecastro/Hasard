#[doc = "Register `interface_0` reader"]
pub type R = crate::R<Interface0Spec>;
#[doc = "Register `interface_0` writer"]
pub type W = crate::W<Interface0Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "Interface control register 0\n\nYou can [`read`](crate::Reg::read) this register and get [`interface_0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`interface_0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Interface0Spec;
impl crate::RegisterSpec for Interface0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`interface_0::R`](R) reader structure"]
impl crate::Readable for Interface0Spec {}
#[doc = "`write(|w| ..)` method takes [`interface_0::W`](W) writer structure"]
impl crate::Writable for Interface0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets interface_0 to value 0"]
impl crate::Resettable for Interface0Spec {}
