#[doc = "Register `analog_1` reader"]
pub type R = crate::R<Analog1Spec>;
#[doc = "Register `analog_1` writer"]
pub type W = crate::W<Analog1Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "Analog signal configuration 1\n\nYou can [`read`](crate::Reg::read) this register and get [`analog_1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`analog_1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Analog1Spec;
impl crate::RegisterSpec for Analog1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`analog_1::R`](R) reader structure"]
impl crate::Readable for Analog1Spec {}
#[doc = "`write(|w| ..)` method takes [`analog_1::W`](W) writer structure"]
impl crate::Writable for Analog1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets analog_1 to value 0"]
impl crate::Resettable for Analog1Spec {}
