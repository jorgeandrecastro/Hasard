#[doc = "Register `GPIO_INTERRUPT_PRO_NMI_MAP` reader"]
pub type R = crate::R<GpioInterruptProNmiMapSpec>;
#[doc = "Register `GPIO_INTERRUPT_PRO_NMI_MAP` writer"]
pub type W = crate::W<GpioInterruptProNmiMapSpec>;
#[doc = "Field `GPIO_INTERRUPT_PRO_NMI_MAP` reader - reg_core0_gpio_interrupt_pro_nmi_map"]
pub type GpioInterruptProNmiMapR = crate::FieldReader;
#[doc = "Field `GPIO_INTERRUPT_PRO_NMI_MAP` writer - reg_core0_gpio_interrupt_pro_nmi_map"]
pub type GpioInterruptProNmiMapW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
impl R {
    #[doc = "Bits 0:4 - reg_core0_gpio_interrupt_pro_nmi_map"]
    #[inline(always)]
    pub fn gpio_interrupt_pro_nmi_map(&self) -> GpioInterruptProNmiMapR {
        GpioInterruptProNmiMapR::new((self.bits & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:4 - reg_core0_gpio_interrupt_pro_nmi_map"]
    #[inline(always)]
    pub fn gpio_interrupt_pro_nmi_map(&mut self) -> GpioInterruptProNmiMapW<'_, GpioInterruptProNmiMapSpec> {
        GpioInterruptProNmiMapW::new(self, 0)
    }
}
#[doc = "gpio_pro intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_interrupt_pro_nmi_map::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_interrupt_pro_nmi_map::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpioInterruptProNmiMapSpec;
impl crate::RegisterSpec for GpioInterruptProNmiMapSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpio_interrupt_pro_nmi_map::R`](R) reader structure"]
impl crate::Readable for GpioInterruptProNmiMapSpec {}
#[doc = "`write(|w| ..)` method takes [`gpio_interrupt_pro_nmi_map::W`](W) writer structure"]
impl crate::Writable for GpioInterruptProNmiMapSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets GPIO_INTERRUPT_PRO_NMI_MAP to value 0"]
impl crate::Resettable for GpioInterruptProNmiMapSpec {}
