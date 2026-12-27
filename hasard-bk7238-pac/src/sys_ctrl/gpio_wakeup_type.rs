#[doc = "Register `gpio_wakeup_type` reader"]
pub type R = crate::R<GpioWakeupTypeSpec>;
#[doc = "Register `gpio_wakeup_type` writer"]
pub type W = crate::W<GpioWakeupTypeSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "gpio_wakeup_type register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_wakeup_type::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_wakeup_type::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpioWakeupTypeSpec;
impl crate::RegisterSpec for GpioWakeupTypeSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpio_wakeup_type::R`](R) reader structure"]
impl crate::Readable for GpioWakeupTypeSpec {}
#[doc = "`write(|w| ..)` method takes [`gpio_wakeup_type::W`](W) writer structure"]
impl crate::Writable for GpioWakeupTypeSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpio_wakeup_type to value 0"]
impl crate::Resettable for GpioWakeupTypeSpec {}
