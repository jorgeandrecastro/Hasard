#[doc = "Register `gpio_wakeup_type_select` reader"]
pub type R = crate::R<GpioWakeupTypeSelectSpec>;
#[doc = "Register `gpio_wakeup_type_select` writer"]
pub type W = crate::W<GpioWakeupTypeSelectSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "gpio_wakeup_type_select register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_wakeup_type_select::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_wakeup_type_select::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpioWakeupTypeSelectSpec;
impl crate::RegisterSpec for GpioWakeupTypeSelectSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpio_wakeup_type_select::R`](R) reader structure"]
impl crate::Readable for GpioWakeupTypeSelectSpec {}
#[doc = "`write(|w| ..)` method takes [`gpio_wakeup_type_select::W`](W) writer structure"]
impl crate::Writable for GpioWakeupTypeSelectSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpio_wakeup_type_select to value 0"]
impl crate::Resettable for GpioWakeupTypeSelectSpec {}
