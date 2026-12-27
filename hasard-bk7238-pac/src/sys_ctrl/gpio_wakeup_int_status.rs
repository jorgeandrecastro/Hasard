#[doc = "Register `gpio_wakeup_int_status` reader"]
pub type R = crate::R<GpioWakeupIntStatusSpec>;
#[doc = "Register `gpio_wakeup_int_status` writer"]
pub type W = crate::W<GpioWakeupIntStatusSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "gpio_wakeup_int_status register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_wakeup_int_status::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_wakeup_int_status::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpioWakeupIntStatusSpec;
impl crate::RegisterSpec for GpioWakeupIntStatusSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpio_wakeup_int_status::R`](R) reader structure"]
impl crate::Readable for GpioWakeupIntStatusSpec {}
#[doc = "`write(|w| ..)` method takes [`gpio_wakeup_int_status::W`](W) writer structure"]
impl crate::Writable for GpioWakeupIntStatusSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpio_wakeup_int_status to value 0"]
impl crate::Resettable for GpioWakeupIntStatusSpec {}
