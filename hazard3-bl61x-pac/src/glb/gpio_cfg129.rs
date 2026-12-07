#[doc = "Register `gpio_cfg129` reader"]
pub type R = crate::R<GpioCfg129Spec>;
#[doc = "Register `gpio_cfg129` writer"]
pub type W = crate::W<GpioCfg129Spec>;
#[doc = "Field `reg2_gpio_32_i` reader - "]
pub type Reg2Gpio32IR = crate::BitReader;
#[doc = "Field `reg2_gpio_33_i` reader - "]
pub type Reg2Gpio33IR = crate::BitReader;
#[doc = "Field `reg2_gpio_34_i` reader - "]
pub type Reg2Gpio34IR = crate::BitReader;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg2_gpio_32_i(&self) -> Reg2Gpio32IR {
        Reg2Gpio32IR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg2_gpio_33_i(&self) -> Reg2Gpio33IR {
        Reg2Gpio33IR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn reg2_gpio_34_i(&self) -> Reg2Gpio34IR {
        Reg2Gpio34IR::new(((self.bits >> 2) & 1) != 0)
    }
}
impl W {}
#[doc = "gpio_cfg129 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg129::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg129::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpioCfg129Spec;
impl crate::RegisterSpec for GpioCfg129Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpio_cfg129::R`](R) reader structure"]
impl crate::Readable for GpioCfg129Spec {}
#[doc = "`write(|w| ..)` method takes [`gpio_cfg129::W`](W) writer structure"]
impl crate::Writable for GpioCfg129Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpio_cfg129 to value 0"]
impl crate::Resettable for GpioCfg129Spec {}
