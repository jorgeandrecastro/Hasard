#[doc = "Register `gpio_cfg141` reader"]
pub type R = crate::R<GpioCfg141Spec>;
#[doc = "Register `gpio_cfg141` writer"]
pub type W = crate::W<GpioCfg141Spec>;
#[doc = "Field `reg2_gpio_32_clr` reader - "]
pub type Reg2Gpio32ClrR = crate::BitReader;
#[doc = "Field `reg2_gpio_32_clr` writer - "]
pub type Reg2Gpio32ClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg2_gpio_33_clr` reader - "]
pub type Reg2Gpio33ClrR = crate::BitReader;
#[doc = "Field `reg2_gpio_33_clr` writer - "]
pub type Reg2Gpio33ClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg2_gpio_34_clr` reader - "]
pub type Reg2Gpio34ClrR = crate::BitReader;
#[doc = "Field `reg2_gpio_34_clr` writer - "]
pub type Reg2Gpio34ClrW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg2_gpio_32_clr(&self) -> Reg2Gpio32ClrR {
        Reg2Gpio32ClrR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg2_gpio_33_clr(&self) -> Reg2Gpio33ClrR {
        Reg2Gpio33ClrR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn reg2_gpio_34_clr(&self) -> Reg2Gpio34ClrR {
        Reg2Gpio34ClrR::new(((self.bits >> 2) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg2_gpio_32_clr(&mut self) -> Reg2Gpio32ClrW<'_, GpioCfg141Spec> {
        Reg2Gpio32ClrW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg2_gpio_33_clr(&mut self) -> Reg2Gpio33ClrW<'_, GpioCfg141Spec> {
        Reg2Gpio33ClrW::new(self, 1)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn reg2_gpio_34_clr(&mut self) -> Reg2Gpio34ClrW<'_, GpioCfg141Spec> {
        Reg2Gpio34ClrW::new(self, 2)
    }
}
#[doc = "gpio_cfg141 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg141::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg141::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpioCfg141Spec;
impl crate::RegisterSpec for GpioCfg141Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpio_cfg141::R`](R) reader structure"]
impl crate::Readable for GpioCfg141Spec {}
#[doc = "`write(|w| ..)` method takes [`gpio_cfg141::W`](W) writer structure"]
impl crate::Writable for GpioCfg141Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpio_cfg141 to value 0"]
impl crate::Resettable for GpioCfg141Spec {}
