#[doc = "Register `gpio_cfg61` reader"]
pub type R = crate::R<GpioCfg61Spec>;
#[doc = "Register `gpio_cfg61` writer"]
pub type W = crate::W<GpioCfg61Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "gpio_cfg61 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg61::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg61::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpioCfg61Spec;
impl crate::RegisterSpec for GpioCfg61Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpio_cfg61::R`](R) reader structure"]
impl crate::Readable for GpioCfg61Spec {}
#[doc = "`write(|w| ..)` method takes [`gpio_cfg61::W`](W) writer structure"]
impl crate::Writable for GpioCfg61Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpio_cfg61 to value 0"]
impl crate::Resettable for GpioCfg61Spec {}
