#[doc = "Register `PAD_HOLD` reader"]
pub type R = crate::R<PadHoldSpec>;
#[doc = "Register `PAD_HOLD` writer"]
pub type W = crate::W<PadHoldSpec>;
#[doc = "Field `GPIO_PIN0_HOLD` reader - the hold configure of rtc gpio0"]
pub type GpioPin0HoldR = crate::BitReader;
#[doc = "Field `GPIO_PIN0_HOLD` writer - the hold configure of rtc gpio0"]
pub type GpioPin0HoldW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `GPIO_PIN1_HOLD` reader - the hold configure of rtc gpio1"]
pub type GpioPin1HoldR = crate::BitReader;
#[doc = "Field `GPIO_PIN1_HOLD` writer - the hold configure of rtc gpio1"]
pub type GpioPin1HoldW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `GPIO_PIN2_HOLD` reader - the hold configure of rtc gpio2"]
pub type GpioPin2HoldR = crate::BitReader;
#[doc = "Field `GPIO_PIN2_HOLD` writer - the hold configure of rtc gpio2"]
pub type GpioPin2HoldW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `GPIO_PIN3_HOLD` reader - the hold configure of rtc gpio3"]
pub type GpioPin3HoldR = crate::BitReader;
#[doc = "Field `GPIO_PIN3_HOLD` writer - the hold configure of rtc gpio3"]
pub type GpioPin3HoldW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `GPIO_PIN4_HOLD` reader - the hold configure of rtc gpio4"]
pub type GpioPin4HoldR = crate::BitReader;
#[doc = "Field `GPIO_PIN4_HOLD` writer - the hold configure of rtc gpio4"]
pub type GpioPin4HoldW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `GPIO_PIN5_HOLD` reader - the hold configure of rtc gpio5"]
pub type GpioPin5HoldR = crate::BitReader;
#[doc = "Field `GPIO_PIN5_HOLD` writer - the hold configure of rtc gpio5"]
pub type GpioPin5HoldW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - the hold configure of rtc gpio0"]
    #[inline(always)]
    pub fn gpio_pin0_hold(&self) -> GpioPin0HoldR {
        GpioPin0HoldR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - the hold configure of rtc gpio1"]
    #[inline(always)]
    pub fn gpio_pin1_hold(&self) -> GpioPin1HoldR {
        GpioPin1HoldR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - the hold configure of rtc gpio2"]
    #[inline(always)]
    pub fn gpio_pin2_hold(&self) -> GpioPin2HoldR {
        GpioPin2HoldR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - the hold configure of rtc gpio3"]
    #[inline(always)]
    pub fn gpio_pin3_hold(&self) -> GpioPin3HoldR {
        GpioPin3HoldR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - the hold configure of rtc gpio4"]
    #[inline(always)]
    pub fn gpio_pin4_hold(&self) -> GpioPin4HoldR {
        GpioPin4HoldR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - the hold configure of rtc gpio5"]
    #[inline(always)]
    pub fn gpio_pin5_hold(&self) -> GpioPin5HoldR {
        GpioPin5HoldR::new(((self.bits >> 5) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - the hold configure of rtc gpio0"]
    #[inline(always)]
    pub fn gpio_pin0_hold(&mut self) -> GpioPin0HoldW<'_, PadHoldSpec> {
        GpioPin0HoldW::new(self, 0)
    }
    #[doc = "Bit 1 - the hold configure of rtc gpio1"]
    #[inline(always)]
    pub fn gpio_pin1_hold(&mut self) -> GpioPin1HoldW<'_, PadHoldSpec> {
        GpioPin1HoldW::new(self, 1)
    }
    #[doc = "Bit 2 - the hold configure of rtc gpio2"]
    #[inline(always)]
    pub fn gpio_pin2_hold(&mut self) -> GpioPin2HoldW<'_, PadHoldSpec> {
        GpioPin2HoldW::new(self, 2)
    }
    #[doc = "Bit 3 - the hold configure of rtc gpio3"]
    #[inline(always)]
    pub fn gpio_pin3_hold(&mut self) -> GpioPin3HoldW<'_, PadHoldSpec> {
        GpioPin3HoldW::new(self, 3)
    }
    #[doc = "Bit 4 - the hold configure of rtc gpio4"]
    #[inline(always)]
    pub fn gpio_pin4_hold(&mut self) -> GpioPin4HoldW<'_, PadHoldSpec> {
        GpioPin4HoldW::new(self, 4)
    }
    #[doc = "Bit 5 - the hold configure of rtc gpio5"]
    #[inline(always)]
    pub fn gpio_pin5_hold(&mut self) -> GpioPin5HoldW<'_, PadHoldSpec> {
        GpioPin5HoldW::new(self, 5)
    }
}
#[doc = "rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`pad_hold::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pad_hold::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PadHoldSpec;
impl crate::RegisterSpec for PadHoldSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pad_hold::R`](R) reader structure"]
impl crate::Readable for PadHoldSpec {}
#[doc = "`write(|w| ..)` method takes [`pad_hold::W`](W) writer structure"]
impl crate::Writable for PadHoldSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets PAD_HOLD to value 0"]
impl crate::Resettable for PadHoldSpec {}
