#[doc = "Register `gpio_intsta2` reader"]
pub type R = crate::R<GpioIntsta2Spec>;
#[doc = "Register `gpio_intsta2` writer"]
pub type W = crate::W<GpioIntsta2Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "gpio_intsta2 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_intsta2::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_intsta2::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpioIntsta2Spec;
impl crate::RegisterSpec for GpioIntsta2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpio_intsta2::R`](R) reader structure"]
impl crate::Readable for GpioIntsta2Spec {}
#[doc = "`write(|w| ..)` method takes [`gpio_intsta2::W`](W) writer structure"]
impl crate::Writable for GpioIntsta2Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpio_intsta2 to value 0"]
impl crate::Resettable for GpioIntsta2Spec {}
