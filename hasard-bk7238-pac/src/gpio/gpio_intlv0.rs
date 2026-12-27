#[doc = "Register `gpio_intlv0` reader"]
pub type R = crate::R<GpioIntlv0Spec>;
#[doc = "Register `gpio_intlv0` writer"]
pub type W = crate::W<GpioIntlv0Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "gpio_intlv0 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_intlv0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_intlv0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpioIntlv0Spec;
impl crate::RegisterSpec for GpioIntlv0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpio_intlv0::R`](R) reader structure"]
impl crate::Readable for GpioIntlv0Spec {}
#[doc = "`write(|w| ..)` method takes [`gpio_intlv0::W`](W) writer structure"]
impl crate::Writable for GpioIntlv0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpio_intlv0 to value 0"]
impl crate::Resettable for GpioIntlv0Spec {}
