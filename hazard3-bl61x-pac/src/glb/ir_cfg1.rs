#[doc = "Register `ir_cfg1` reader"]
pub type R = crate::R<IrCfg1Spec>;
#[doc = "Register `ir_cfg1` writer"]
pub type W = crate::W<IrCfg1Spec>;
#[doc = "Field `ir_rx_gpio_sel` reader - "]
pub type IrRxGpioSelR = crate::FieldReader;
#[doc = "Field `ir_rx_gpio_sel` writer - "]
pub type IrRxGpioSelW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
impl R {
    #[doc = "Bits 8:11"]
    #[inline(always)]
    pub fn ir_rx_gpio_sel(&self) -> IrRxGpioSelR {
        IrRxGpioSelR::new(((self.bits >> 8) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Bits 8:11"]
    #[inline(always)]
    pub fn ir_rx_gpio_sel(&mut self) -> IrRxGpioSelW<'_, IrCfg1Spec> {
        IrRxGpioSelW::new(self, 8)
    }
}
#[doc = "ir_cfg1 register\n\nYou can [`read`](crate::Reg::read) this register and get [`ir_cfg1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ir_cfg1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IrCfg1Spec;
impl crate::RegisterSpec for IrCfg1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ir_cfg1::R`](R) reader structure"]
impl crate::Readable for IrCfg1Spec {}
#[doc = "`write(|w| ..)` method takes [`ir_cfg1::W`](W) writer structure"]
impl crate::Writable for IrCfg1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ir_cfg1 to value 0"]
impl crate::Resettable for IrCfg1Spec {}
