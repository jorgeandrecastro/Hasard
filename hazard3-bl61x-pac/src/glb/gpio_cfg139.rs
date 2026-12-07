#[doc = "Register `gpio_cfg139` reader"]
pub type R = crate::R<GpioCfg139Spec>;
#[doc = "Register `gpio_cfg139` writer"]
pub type W = crate::W<GpioCfg139Spec>;
#[doc = "Field `reg2_gpio_32_set` reader - "]
pub type Reg2Gpio32SetR = crate::BitReader;
#[doc = "Field `reg2_gpio_32_set` writer - "]
pub type Reg2Gpio32SetW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg2_gpio_33_set` reader - "]
pub type Reg2Gpio33SetR = crate::BitReader;
#[doc = "Field `reg2_gpio_33_set` writer - "]
pub type Reg2Gpio33SetW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg2_gpio_34_set` reader - "]
pub type Reg2Gpio34SetR = crate::BitReader;
#[doc = "Field `reg2_gpio_34_set` writer - "]
pub type Reg2Gpio34SetW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg2_gpio_32_set(&self) -> Reg2Gpio32SetR {
        Reg2Gpio32SetR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg2_gpio_33_set(&self) -> Reg2Gpio33SetR {
        Reg2Gpio33SetR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn reg2_gpio_34_set(&self) -> Reg2Gpio34SetR {
        Reg2Gpio34SetR::new(((self.bits >> 2) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg2_gpio_32_set(&mut self) -> Reg2Gpio32SetW<'_, GpioCfg139Spec> {
        Reg2Gpio32SetW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg2_gpio_33_set(&mut self) -> Reg2Gpio33SetW<'_, GpioCfg139Spec> {
        Reg2Gpio33SetW::new(self, 1)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn reg2_gpio_34_set(&mut self) -> Reg2Gpio34SetW<'_, GpioCfg139Spec> {
        Reg2Gpio34SetW::new(self, 2)
    }
}
#[doc = "gpio_cfg139 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg139::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg139::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpioCfg139Spec;
impl crate::RegisterSpec for GpioCfg139Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpio_cfg139::R`](R) reader structure"]
impl crate::Readable for GpioCfg139Spec {}
#[doc = "`write(|w| ..)` method takes [`gpio_cfg139::W`](W) writer structure"]
impl crate::Writable for GpioCfg139Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpio_cfg139 to value 0"]
impl crate::Resettable for GpioCfg139Spec {}
