#[doc = "Register `gpio_cfg63` reader"]
pub type R = crate::R<GpioCfg63Spec>;
#[doc = "Register `gpio_cfg63` writer"]
pub type W = crate::W<GpioCfg63Spec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "gpio_cfg63 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg63::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg63::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpioCfg63Spec;
impl crate::RegisterSpec for GpioCfg63Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpio_cfg63::R`](R) reader structure"]
impl crate::Readable for GpioCfg63Spec {}
#[doc = "`write(|w| ..)` method takes [`gpio_cfg63::W`](W) writer structure"]
impl crate::Writable for GpioCfg63Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpio_cfg63 to value 0"]
impl crate::Resettable for GpioCfg63Spec {}
