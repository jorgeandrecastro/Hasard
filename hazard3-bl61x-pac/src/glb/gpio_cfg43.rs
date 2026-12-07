#[doc = "Register `gpio_cfg43` reader"]
pub type R = crate::R<GpioCfg43Spec>;
#[doc = "Register `gpio_cfg43` writer"]
pub type W = crate::W<GpioCfg43Spec>;
#[doc = "Field `reg_gpio_43_ie` reader - "]
pub type RegGpio43IeR = crate::BitReader;
#[doc = "Field `reg_gpio_43_ie` writer - "]
pub type RegGpio43IeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_43_smt` reader - "]
pub type RegGpio43SmtR = crate::BitReader;
#[doc = "Field `reg_gpio_43_smt` writer - "]
pub type RegGpio43SmtW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_43_drv` reader - "]
pub type RegGpio43DrvR = crate::FieldReader;
#[doc = "Field `reg_gpio_43_drv` writer - "]
pub type RegGpio43DrvW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `reg_gpio_43_pu` reader - "]
pub type RegGpio43PuR = crate::BitReader;
#[doc = "Field `reg_gpio_43_pu` writer - "]
pub type RegGpio43PuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_43_pd` reader - "]
pub type RegGpio43PdR = crate::BitReader;
#[doc = "Field `reg_gpio_43_pd` writer - "]
pub type RegGpio43PdW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_43_ie(&self) -> RegGpio43IeR {
        RegGpio43IeR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_43_smt(&self) -> RegGpio43SmtR {
        RegGpio43SmtR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_43_drv(&self) -> RegGpio43DrvR {
        RegGpio43DrvR::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_43_pu(&self) -> RegGpio43PuR {
        RegGpio43PuR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_43_pd(&self) -> RegGpio43PdR {
        RegGpio43PdR::new(((self.bits >> 5) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_43_ie(&mut self) -> RegGpio43IeW<'_, GpioCfg43Spec> {
        RegGpio43IeW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_43_smt(&mut self) -> RegGpio43SmtW<'_, GpioCfg43Spec> {
        RegGpio43SmtW::new(self, 1)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_43_drv(&mut self) -> RegGpio43DrvW<'_, GpioCfg43Spec> {
        RegGpio43DrvW::new(self, 2)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_43_pu(&mut self) -> RegGpio43PuW<'_, GpioCfg43Spec> {
        RegGpio43PuW::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_43_pd(&mut self) -> RegGpio43PdW<'_, GpioCfg43Spec> {
        RegGpio43PdW::new(self, 5)
    }
}
#[doc = "gpio_cfg43 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg43::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg43::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpioCfg43Spec;
impl crate::RegisterSpec for GpioCfg43Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpio_cfg43::R`](R) reader structure"]
impl crate::Readable for GpioCfg43Spec {}
#[doc = "`write(|w| ..)` method takes [`gpio_cfg43::W`](W) writer structure"]
impl crate::Writable for GpioCfg43Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpio_cfg43 to value 0x02"]
impl crate::Resettable for GpioCfg43Spec {
    const RESET_VALUE: u32 = 0x02;
}
