#[doc = "Register `gpio_cfg144` reader"]
pub type R = crate::R<GpioCfg144Spec>;
#[doc = "Register `gpio_cfg144` writer"]
pub type W = crate::W<GpioCfg144Spec>;
#[doc = "Field `gpio_tx_data_to_fifo` writer - "]
pub type GpioTxDataToFifoW<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
impl W {
    #[doc = "Bits 0:15"]
    #[inline(always)]
    pub fn gpio_tx_data_to_fifo(&mut self) -> GpioTxDataToFifoW<'_, GpioCfg144Spec> {
        GpioTxDataToFifoW::new(self, 0)
    }
}
#[doc = "gpio_cfg144 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg144::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg144::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpioCfg144Spec;
impl crate::RegisterSpec for GpioCfg144Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpio_cfg144::R`](R) reader structure"]
impl crate::Readable for GpioCfg144Spec {}
#[doc = "`write(|w| ..)` method takes [`gpio_cfg144::W`](W) writer structure"]
impl crate::Writable for GpioCfg144Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpio_cfg144 to value 0"]
impl crate::Resettable for GpioCfg144Spec {}
