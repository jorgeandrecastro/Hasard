#[doc = "Register `gpio_dbg_cfg` reader"]
pub type R = crate::R<GpioDbgCfgSpec>;
#[doc = "Register `gpio_dbg_cfg` writer"]
pub type W = crate::W<GpioDbgCfgSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "gpio_dbg_cfg register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_dbg_cfg::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_dbg_cfg::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpioDbgCfgSpec;
impl crate::RegisterSpec for GpioDbgCfgSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpio_dbg_cfg::R`](R) reader structure"]
impl crate::Readable for GpioDbgCfgSpec {}
#[doc = "`write(|w| ..)` method takes [`gpio_dbg_cfg::W`](W) writer structure"]
impl crate::Writable for GpioDbgCfgSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpio_dbg_cfg to value 0"]
impl crate::Resettable for GpioDbgCfgSpec {}
