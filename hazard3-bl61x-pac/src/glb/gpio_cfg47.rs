#[doc = "Register `gpio_cfg47` reader"]
pub type R = crate::R<GpioCfg47Spec>;
#[doc = "Register `gpio_cfg47` writer"]
pub type W = crate::W<GpioCfg47Spec>;
#[doc = "Field `reg_gpio_47_ie` reader - "]
pub type RegGpio47IeR = crate::BitReader;
#[doc = "Field `reg_gpio_47_ie` writer - "]
pub type RegGpio47IeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_47_smt` reader - "]
pub type RegGpio47SmtR = crate::BitReader;
#[doc = "Field `reg_gpio_47_smt` writer - "]
pub type RegGpio47SmtW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_47_drv` reader - "]
pub type RegGpio47DrvR = crate::FieldReader;
#[doc = "Field `reg_gpio_47_drv` writer - "]
pub type RegGpio47DrvW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `reg_gpio_47_pu` reader - "]
pub type RegGpio47PuR = crate::BitReader;
#[doc = "Field `reg_gpio_47_pu` writer - "]
pub type RegGpio47PuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_47_pd` reader - "]
pub type RegGpio47PdR = crate::BitReader;
#[doc = "Field `reg_gpio_47_pd` writer - "]
pub type RegGpio47PdW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_47_ie(&self) -> RegGpio47IeR {
        RegGpio47IeR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_47_smt(&self) -> RegGpio47SmtR {
        RegGpio47SmtR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_47_drv(&self) -> RegGpio47DrvR {
        RegGpio47DrvR::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_47_pu(&self) -> RegGpio47PuR {
        RegGpio47PuR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_47_pd(&self) -> RegGpio47PdR {
        RegGpio47PdR::new(((self.bits >> 5) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_47_ie(&mut self) -> RegGpio47IeW<'_, GpioCfg47Spec> {
        RegGpio47IeW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_47_smt(&mut self) -> RegGpio47SmtW<'_, GpioCfg47Spec> {
        RegGpio47SmtW::new(self, 1)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_47_drv(&mut self) -> RegGpio47DrvW<'_, GpioCfg47Spec> {
        RegGpio47DrvW::new(self, 2)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_47_pu(&mut self) -> RegGpio47PuW<'_, GpioCfg47Spec> {
        RegGpio47PuW::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_47_pd(&mut self) -> RegGpio47PdW<'_, GpioCfg47Spec> {
        RegGpio47PdW::new(self, 5)
    }
}
#[doc = "gpio_cfg47 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg47::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg47::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpioCfg47Spec;
impl crate::RegisterSpec for GpioCfg47Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpio_cfg47::R`](R) reader structure"]
impl crate::Readable for GpioCfg47Spec {}
#[doc = "`write(|w| ..)` method takes [`gpio_cfg47::W`](W) writer structure"]
impl crate::Writable for GpioCfg47Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpio_cfg47 to value 0x02"]
impl crate::Resettable for GpioCfg47Spec {
    const RESET_VALUE: u32 = 0x02;
}
