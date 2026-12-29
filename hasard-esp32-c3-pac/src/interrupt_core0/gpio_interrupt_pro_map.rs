#[doc = "Register `GPIO_INTERRUPT_PRO_MAP` reader"]
pub type R = crate::R<GpioInterruptProMapSpec>;
#[doc = "Register `GPIO_INTERRUPT_PRO_MAP` writer"]
pub type W = crate::W<GpioInterruptProMapSpec>;
#[doc = "Field `GPIO_INTERRUPT_PRO_MAP` reader - reg_core0_gpio_interrupt_pro_map"]
pub type GpioInterruptProMapR = crate::FieldReader;
#[doc = "Field `GPIO_INTERRUPT_PRO_MAP` writer - reg_core0_gpio_interrupt_pro_map"]
pub type GpioInterruptProMapW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
impl R {
    #[doc = "Bits 0:4 - reg_core0_gpio_interrupt_pro_map"]
    #[inline(always)]
    pub fn gpio_interrupt_pro_map(&self) -> GpioInterruptProMapR {
        GpioInterruptProMapR::new((self.bits & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:4 - reg_core0_gpio_interrupt_pro_map"]
    #[inline(always)]
    pub fn gpio_interrupt_pro_map(&mut self) -> GpioInterruptProMapW<'_, GpioInterruptProMapSpec> {
        GpioInterruptProMapW::new(self, 0)
    }
}
#[doc = "gpio intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_interrupt_pro_map::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_interrupt_pro_map::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpioInterruptProMapSpec;
impl crate::RegisterSpec for GpioInterruptProMapSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpio_interrupt_pro_map::R`](R) reader structure"]
impl crate::Readable for GpioInterruptProMapSpec {}
#[doc = "`write(|w| ..)` method takes [`gpio_interrupt_pro_map::W`](W) writer structure"]
impl crate::Writable for GpioInterruptProMapSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets GPIO_INTERRUPT_PRO_MAP to value 0"]
impl crate::Resettable for GpioInterruptProMapSpec {}
