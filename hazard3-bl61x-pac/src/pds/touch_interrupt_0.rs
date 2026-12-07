#[doc = "Register `touch_interrupt_0` reader"]
pub type R = crate::R<TouchInterrupt0Spec>;
#[doc = "Register `touch_interrupt_0` writer"]
pub type W = crate::W<TouchInterrupt0Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "??\n\nYou can [`read`](crate::Reg::read) this register and get [`touch_interrupt_0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`touch_interrupt_0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TouchInterrupt0Spec;
impl crate::RegisterSpec for TouchInterrupt0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`touch_interrupt_0::R`](R) reader structure"]
impl crate::Readable for TouchInterrupt0Spec {}
#[doc = "`write(|w| ..)` method takes [`touch_interrupt_0::W`](W) writer structure"]
impl crate::Writable for TouchInterrupt0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets touch_interrupt_0 to value 0"]
impl crate::Resettable for TouchInterrupt0Spec {}
