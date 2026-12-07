#[doc = "Register `timer_gpio_lat1` reader"]
pub type R = crate::R<TimerGpioLat1Spec>;
#[doc = "Register `timer_gpio_lat1` writer"]
pub type W = crate::W<TimerGpioLat1Spec>;
#[doc = "Field `timer_gpio_lat1` reader - "]
pub type TimerGpioLat1R = crate::FieldReader<u32>;
#[doc = "Field `timer_gpio_lat1` writer - "]
pub type TimerGpioLat1W<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31"]
    #[inline(always)]
    pub fn timer_gpio_lat1(&self) -> TimerGpioLat1R {
        TimerGpioLat1R::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31"]
    #[inline(always)]
    pub fn timer_gpio_lat1(&mut self) -> TimerGpioLat1W<'_, TimerGpioLat1Spec> {
        TimerGpioLat1W::new(self, 0)
    }
}
#[doc = "timer_gpio_lat1 (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`timer_gpio_lat1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer_gpio_lat1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TimerGpioLat1Spec;
impl crate::RegisterSpec for TimerGpioLat1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`timer_gpio_lat1::R`](R) reader structure"]
impl crate::Readable for TimerGpioLat1Spec {}
#[doc = "`write(|w| ..)` method takes [`timer_gpio_lat1::W`](W) writer structure"]
impl crate::Writable for TimerGpioLat1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets timer_gpio_lat1 to value 0"]
impl crate::Resettable for TimerGpioLat1Spec {}
