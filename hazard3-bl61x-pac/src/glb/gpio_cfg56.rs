#[doc = "Register `gpio_cfg56` reader"]
pub type R = crate::R<GpioCfg56Spec>;
#[doc = "Register `gpio_cfg56` writer"]
pub type W = crate::W<GpioCfg56Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "gpio_cfg56 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg56::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg56::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpioCfg56Spec;
impl crate::RegisterSpec for GpioCfg56Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpio_cfg56::R`](R) reader structure"]
impl crate::Readable for GpioCfg56Spec {}
#[doc = "`write(|w| ..)` method takes [`gpio_cfg56::W`](W) writer structure"]
impl crate::Writable for GpioCfg56Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpio_cfg56 to value 0"]
impl crate::Resettable for GpioCfg56Spec {}
