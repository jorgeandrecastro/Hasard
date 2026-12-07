#[doc = "Register `timer_gpio` reader"]
pub type R = crate::R<TimerGpioSpec>;
#[doc = "Register `timer_gpio` writer"]
pub type W = crate::W<TimerGpioSpec>;
#[doc = "Field `timer0_gpio_en` reader - "]
pub type Timer0GpioEnR = crate::BitReader;
#[doc = "Field `timer0_gpio_en` writer - "]
pub type Timer0GpioEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `timer0_gpio_inv` reader - "]
pub type Timer0GpioInvR = crate::BitReader;
#[doc = "Field `timer0_gpio_inv` writer - "]
pub type Timer0GpioInvW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `timer1_gpio_inv` reader - "]
pub type Timer1GpioInvR = crate::BitReader;
#[doc = "Field `timer1_gpio_inv` writer - "]
pub type Timer1GpioInvW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `timer_wdt_gpio_inv` reader - "]
pub type TimerWdtGpioInvR = crate::BitReader;
#[doc = "Field `timer_wdt_gpio_inv` writer - "]
pub type TimerWdtGpioInvW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `timer_gpio_lat_ok` reader - "]
pub type TimerGpioLatOkR = crate::BitReader;
#[doc = "Field `timer_gpio_lat_ok` writer - "]
pub type TimerGpioLatOkW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn timer0_gpio_en(&self) -> Timer0GpioEnR {
        Timer0GpioEnR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn timer0_gpio_inv(&self) -> Timer0GpioInvR {
        Timer0GpioInvR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn timer1_gpio_inv(&self) -> Timer1GpioInvR {
        Timer1GpioInvR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn timer_wdt_gpio_inv(&self) -> TimerWdtGpioInvR {
        TimerWdtGpioInvR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn timer_gpio_lat_ok(&self) -> TimerGpioLatOkR {
        TimerGpioLatOkR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn timer0_gpio_en(&mut self) -> Timer0GpioEnW<'_, TimerGpioSpec> {
        Timer0GpioEnW::new(self, 1)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn timer0_gpio_inv(&mut self) -> Timer0GpioInvW<'_, TimerGpioSpec> {
        Timer0GpioInvW::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn timer1_gpio_inv(&mut self) -> Timer1GpioInvW<'_, TimerGpioSpec> {
        Timer1GpioInvW::new(self, 6)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn timer_wdt_gpio_inv(&mut self) -> TimerWdtGpioInvW<'_, TimerGpioSpec> {
        TimerWdtGpioInvW::new(self, 7)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn timer_gpio_lat_ok(&mut self) -> TimerGpioLatOkW<'_, TimerGpioSpec> {
        TimerGpioLatOkW::new(self, 31)
    }
}
#[doc = "timer_gpio (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`timer_gpio::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer_gpio::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TimerGpioSpec;
impl crate::RegisterSpec for TimerGpioSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`timer_gpio::R`](R) reader structure"]
impl crate::Readable for TimerGpioSpec {}
#[doc = "`write(|w| ..)` method takes [`timer_gpio::W`](W) writer structure"]
impl crate::Writable for TimerGpioSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets timer_gpio to value 0"]
impl crate::Resettable for TimerGpioSpec {}
