#[doc = "Register `gpio_func_cfg_3` reader"]
pub type R = crate::R<GpioFuncCfg3Spec>;
#[doc = "Register `gpio_func_cfg_3` writer"]
pub type W = crate::W<GpioFuncCfg3Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "gpio_func_cfg_3 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_func_cfg_3::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_func_cfg_3::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpioFuncCfg3Spec;
impl crate::RegisterSpec for GpioFuncCfg3Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpio_func_cfg_3::R`](R) reader structure"]
impl crate::Readable for GpioFuncCfg3Spec {}
#[doc = "`write(|w| ..)` method takes [`gpio_func_cfg_3::W`](W) writer structure"]
impl crate::Writable for GpioFuncCfg3Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpio_func_cfg_3 to value 0"]
impl crate::Resettable for GpioFuncCfg3Spec {}
