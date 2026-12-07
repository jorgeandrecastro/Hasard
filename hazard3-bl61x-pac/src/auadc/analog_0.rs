#[doc = "Register `analog_0` reader"]
pub type R = crate::R<Analog0Spec>;
#[doc = "Register `analog_0` writer"]
pub type W = crate::W<Analog0Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "Analog signal configuration 0\n\nYou can [`read`](crate::Reg::read) this register and get [`analog_0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`analog_0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Analog0Spec;
impl crate::RegisterSpec for Analog0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`analog_0::R`](R) reader structure"]
impl crate::Readable for Analog0Spec {}
#[doc = "`write(|w| ..)` method takes [`analog_0::W`](W) writer structure"]
impl crate::Writable for Analog0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets analog_0 to value 0"]
impl crate::Resettable for Analog0Spec {}
