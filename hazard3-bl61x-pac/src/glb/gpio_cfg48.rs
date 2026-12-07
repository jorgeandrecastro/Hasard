#[doc = "Register `gpio_cfg48` reader"]
pub type R = crate::R<GpioCfg48Spec>;
#[doc = "Register `gpio_cfg48` writer"]
pub type W = crate::W<GpioCfg48Spec>;
#[doc = "Field `reg_gpio_48_ie` reader - "]
pub type RegGpio48IeR = crate::BitReader;
#[doc = "Field `reg_gpio_48_ie` writer - "]
pub type RegGpio48IeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_48_smt` reader - "]
pub type RegGpio48SmtR = crate::BitReader;
#[doc = "Field `reg_gpio_48_smt` writer - "]
pub type RegGpio48SmtW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_48_drv` reader - "]
pub type RegGpio48DrvR = crate::FieldReader;
#[doc = "Field `reg_gpio_48_drv` writer - "]
pub type RegGpio48DrvW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `reg_gpio_48_pu` reader - "]
pub type RegGpio48PuR = crate::BitReader;
#[doc = "Field `reg_gpio_48_pu` writer - "]
pub type RegGpio48PuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_48_pd` reader - "]
pub type RegGpio48PdR = crate::BitReader;
#[doc = "Field `reg_gpio_48_pd` writer - "]
pub type RegGpio48PdW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_48_ie(&self) -> RegGpio48IeR {
        RegGpio48IeR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_48_smt(&self) -> RegGpio48SmtR {
        RegGpio48SmtR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_48_drv(&self) -> RegGpio48DrvR {
        RegGpio48DrvR::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_48_pu(&self) -> RegGpio48PuR {
        RegGpio48PuR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_48_pd(&self) -> RegGpio48PdR {
        RegGpio48PdR::new(((self.bits >> 5) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_48_ie(&mut self) -> RegGpio48IeW<'_, GpioCfg48Spec> {
        RegGpio48IeW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_48_smt(&mut self) -> RegGpio48SmtW<'_, GpioCfg48Spec> {
        RegGpio48SmtW::new(self, 1)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_48_drv(&mut self) -> RegGpio48DrvW<'_, GpioCfg48Spec> {
        RegGpio48DrvW::new(self, 2)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_48_pu(&mut self) -> RegGpio48PuW<'_, GpioCfg48Spec> {
        RegGpio48PuW::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_48_pd(&mut self) -> RegGpio48PdW<'_, GpioCfg48Spec> {
        RegGpio48PdW::new(self, 5)
    }
}
#[doc = "gpio_cfg48 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg48::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg48::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpioCfg48Spec;
impl crate::RegisterSpec for GpioCfg48Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpio_cfg48::R`](R) reader structure"]
impl crate::Readable for GpioCfg48Spec {}
#[doc = "`write(|w| ..)` method takes [`gpio_cfg48::W`](W) writer structure"]
impl crate::Writable for GpioCfg48Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpio_cfg48 to value 0x02"]
impl crate::Resettable for GpioCfg48Spec {
    const RESET_VALUE: u32 = 0x02;
}
