#[doc = "Register `gpio_intsta` reader"]
pub type R = crate::R<GpioIntstaSpec>;
#[doc = "Register `gpio_intsta` writer"]
pub type W = crate::W<GpioIntstaSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "gpio_intsta register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_intsta::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_intsta::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpioIntstaSpec;
impl crate::RegisterSpec for GpioIntstaSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpio_intsta::R`](R) reader structure"]
impl crate::Readable for GpioIntstaSpec {}
#[doc = "`write(|w| ..)` method takes [`gpio_intsta::W`](W) writer structure"]
impl crate::Writable for GpioIntstaSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpio_intsta to value 0"]
impl crate::Resettable for GpioIntstaSpec {}
