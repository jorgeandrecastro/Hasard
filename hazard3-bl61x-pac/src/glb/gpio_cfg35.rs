#[doc = "Register `gpio_cfg35` reader"]
pub type R = crate::R<GpioCfg35Spec>;
#[doc = "Register `gpio_cfg35` writer"]
pub type W = crate::W<GpioCfg35Spec>;
#[doc = "Field `reg_gpio_35_ie` reader - "]
pub type RegGpio35IeR = crate::BitReader;
#[doc = "Field `reg_gpio_35_ie` writer - "]
pub type RegGpio35IeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_35_smt` reader - "]
pub type RegGpio35SmtR = crate::BitReader;
#[doc = "Field `reg_gpio_35_smt` writer - "]
pub type RegGpio35SmtW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_35_drv` reader - "]
pub type RegGpio35DrvR = crate::FieldReader;
#[doc = "Field `reg_gpio_35_drv` writer - "]
pub type RegGpio35DrvW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `reg_gpio_35_pu` reader - "]
pub type RegGpio35PuR = crate::BitReader;
#[doc = "Field `reg_gpio_35_pu` writer - "]
pub type RegGpio35PuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_35_pd` reader - "]
pub type RegGpio35PdR = crate::BitReader;
#[doc = "Field `reg_gpio_35_pd` writer - "]
pub type RegGpio35PdW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_35_ie(&self) -> RegGpio35IeR {
        RegGpio35IeR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_35_smt(&self) -> RegGpio35SmtR {
        RegGpio35SmtR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_35_drv(&self) -> RegGpio35DrvR {
        RegGpio35DrvR::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_35_pu(&self) -> RegGpio35PuR {
        RegGpio35PuR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_35_pd(&self) -> RegGpio35PdR {
        RegGpio35PdR::new(((self.bits >> 5) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_35_ie(&mut self) -> RegGpio35IeW<'_, GpioCfg35Spec> {
        RegGpio35IeW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_35_smt(&mut self) -> RegGpio35SmtW<'_, GpioCfg35Spec> {
        RegGpio35SmtW::new(self, 1)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_35_drv(&mut self) -> RegGpio35DrvW<'_, GpioCfg35Spec> {
        RegGpio35DrvW::new(self, 2)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_35_pu(&mut self) -> RegGpio35PuW<'_, GpioCfg35Spec> {
        RegGpio35PuW::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_35_pd(&mut self) -> RegGpio35PdW<'_, GpioCfg35Spec> {
        RegGpio35PdW::new(self, 5)
    }
}
#[doc = "gpio_cfg35 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg35::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg35::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpioCfg35Spec;
impl crate::RegisterSpec for GpioCfg35Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpio_cfg35::R`](R) reader structure"]
impl crate::Readable for GpioCfg35Spec {}
#[doc = "`write(|w| ..)` method takes [`gpio_cfg35::W`](W) writer structure"]
impl crate::Writable for GpioCfg35Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpio_cfg35 to value 0x02"]
impl crate::Resettable for GpioCfg35Spec {
    const RESET_VALUE: u32 = 0x02;
}
