#[doc = "Register `gpio_cfg137` reader"]
pub type R = crate::R<GpioCfg137Spec>;
#[doc = "Register `gpio_cfg137` writer"]
pub type W = crate::W<GpioCfg137Spec>;
#[doc = "Field `reg2_gpio_32_o` reader - "]
pub type Reg2Gpio32OR = crate::BitReader;
#[doc = "Field `reg2_gpio_32_o` writer - "]
pub type Reg2Gpio32OW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg2_gpio_33_o` reader - "]
pub type Reg2Gpio33OR = crate::BitReader;
#[doc = "Field `reg2_gpio_33_o` writer - "]
pub type Reg2Gpio33OW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg2_gpio_34_o` reader - "]
pub type Reg2Gpio34OR = crate::BitReader;
#[doc = "Field `reg2_gpio_34_o` writer - "]
pub type Reg2Gpio34OW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg2_gpio_32_o(&self) -> Reg2Gpio32OR {
        Reg2Gpio32OR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg2_gpio_33_o(&self) -> Reg2Gpio33OR {
        Reg2Gpio33OR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn reg2_gpio_34_o(&self) -> Reg2Gpio34OR {
        Reg2Gpio34OR::new(((self.bits >> 2) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg2_gpio_32_o(&mut self) -> Reg2Gpio32OW<'_, GpioCfg137Spec> {
        Reg2Gpio32OW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg2_gpio_33_o(&mut self) -> Reg2Gpio33OW<'_, GpioCfg137Spec> {
        Reg2Gpio33OW::new(self, 1)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn reg2_gpio_34_o(&mut self) -> Reg2Gpio34OW<'_, GpioCfg137Spec> {
        Reg2Gpio34OW::new(self, 2)
    }
}
#[doc = "gpio_cfg137 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg137::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg137::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpioCfg137Spec;
impl crate::RegisterSpec for GpioCfg137Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpio_cfg137::R`](R) reader structure"]
impl crate::Readable for GpioCfg137Spec {}
#[doc = "`write(|w| ..)` method takes [`gpio_cfg137::W`](W) writer structure"]
impl crate::Writable for GpioCfg137Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpio_cfg137 to value 0"]
impl crate::Resettable for GpioCfg137Spec {}
