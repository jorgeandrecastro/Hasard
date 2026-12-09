#[doc = "Register `gpio_cfg55` reader"]
pub type R = crate::R<GpioCfg55Spec>;
#[doc = "Register `gpio_cfg55` writer"]
pub type W = crate::W<GpioCfg55Spec>;
#[doc = "Field `reg_gpio_55_ie` reader - "]
pub type RegGpio55IeR = crate::BitReader;
#[doc = "Field `reg_gpio_55_ie` writer - "]
pub type RegGpio55IeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_55_smt` reader - "]
pub type RegGpio55SmtR = crate::BitReader;
#[doc = "Field `reg_gpio_55_smt` writer - "]
pub type RegGpio55SmtW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_55_drv` reader - "]
pub type RegGpio55DrvR = crate::FieldReader;
#[doc = "Field `reg_gpio_55_drv` writer - "]
pub type RegGpio55DrvW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `reg_gpio_55_pu` reader - "]
pub type RegGpio55PuR = crate::BitReader;
#[doc = "Field `reg_gpio_55_pu` writer - "]
pub type RegGpio55PuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_55_pd` reader - "]
pub type RegGpio55PdR = crate::BitReader;
#[doc = "Field `reg_gpio_55_pd` writer - "]
pub type RegGpio55PdW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_55_ie(&self) -> RegGpio55IeR {
        RegGpio55IeR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_55_smt(&self) -> RegGpio55SmtR {
        RegGpio55SmtR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_55_drv(&self) -> RegGpio55DrvR {
        RegGpio55DrvR::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_55_pu(&self) -> RegGpio55PuR {
        RegGpio55PuR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_55_pd(&self) -> RegGpio55PdR {
        RegGpio55PdR::new(((self.bits >> 5) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_55_ie(&mut self) -> RegGpio55IeW<'_, GpioCfg55Spec> {
        RegGpio55IeW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_55_smt(&mut self) -> RegGpio55SmtW<'_, GpioCfg55Spec> {
        RegGpio55SmtW::new(self, 1)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_55_drv(&mut self) -> RegGpio55DrvW<'_, GpioCfg55Spec> {
        RegGpio55DrvW::new(self, 2)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_55_pu(&mut self) -> RegGpio55PuW<'_, GpioCfg55Spec> {
        RegGpio55PuW::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_55_pd(&mut self) -> RegGpio55PdW<'_, GpioCfg55Spec> {
        RegGpio55PdW::new(self, 5)
    }
}
#[doc = "gpio_cfg55 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg55::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg55::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpioCfg55Spec;
impl crate::RegisterSpec for GpioCfg55Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpio_cfg55::R`](R) reader structure"]
impl crate::Readable for GpioCfg55Spec {}
#[doc = "`write(|w| ..)` method takes [`gpio_cfg55::W`](W) writer structure"]
impl crate::Writable for GpioCfg55Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpio_cfg55 to value 0x02"]
impl crate::Resettable for GpioCfg55Spec {
    const RESET_VALUE: u32 = 0x02;
}
