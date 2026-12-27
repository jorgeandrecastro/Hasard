#[doc = "Register `gpio_func_cfg` reader"]
pub type R = crate::R<GpioFuncCfgSpec>;
#[doc = "Register `gpio_func_cfg` writer"]
pub type W = crate::W<GpioFuncCfgSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "gpio_func_cfg register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_func_cfg::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_func_cfg::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpioFuncCfgSpec;
impl crate::RegisterSpec for GpioFuncCfgSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpio_func_cfg::R`](R) reader structure"]
impl crate::Readable for GpioFuncCfgSpec {}
#[doc = "`write(|w| ..)` method takes [`gpio_func_cfg::W`](W) writer structure"]
impl crate::Writable for GpioFuncCfgSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpio_func_cfg to value 0"]
impl crate::Resettable for GpioFuncCfgSpec {}
