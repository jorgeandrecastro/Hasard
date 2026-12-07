#[doc = "Register `gpio_cfg42` reader"]
pub type R = crate::R<GpioCfg42Spec>;
#[doc = "Register `gpio_cfg42` writer"]
pub type W = crate::W<GpioCfg42Spec>;
#[doc = "Field `reg_gpio_42_ie` reader - "]
pub type RegGpio42IeR = crate::BitReader;
#[doc = "Field `reg_gpio_42_ie` writer - "]
pub type RegGpio42IeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_42_smt` reader - "]
pub type RegGpio42SmtR = crate::BitReader;
#[doc = "Field `reg_gpio_42_smt` writer - "]
pub type RegGpio42SmtW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_42_drv` reader - "]
pub type RegGpio42DrvR = crate::FieldReader;
#[doc = "Field `reg_gpio_42_drv` writer - "]
pub type RegGpio42DrvW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `reg_gpio_42_pu` reader - "]
pub type RegGpio42PuR = crate::BitReader;
#[doc = "Field `reg_gpio_42_pu` writer - "]
pub type RegGpio42PuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_42_pd` reader - "]
pub type RegGpio42PdR = crate::BitReader;
#[doc = "Field `reg_gpio_42_pd` writer - "]
pub type RegGpio42PdW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_42_ie(&self) -> RegGpio42IeR {
        RegGpio42IeR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_42_smt(&self) -> RegGpio42SmtR {
        RegGpio42SmtR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_42_drv(&self) -> RegGpio42DrvR {
        RegGpio42DrvR::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_42_pu(&self) -> RegGpio42PuR {
        RegGpio42PuR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_42_pd(&self) -> RegGpio42PdR {
        RegGpio42PdR::new(((self.bits >> 5) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_42_ie(&mut self) -> RegGpio42IeW<'_, GpioCfg42Spec> {
        RegGpio42IeW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_42_smt(&mut self) -> RegGpio42SmtW<'_, GpioCfg42Spec> {
        RegGpio42SmtW::new(self, 1)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_42_drv(&mut self) -> RegGpio42DrvW<'_, GpioCfg42Spec> {
        RegGpio42DrvW::new(self, 2)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_42_pu(&mut self) -> RegGpio42PuW<'_, GpioCfg42Spec> {
        RegGpio42PuW::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_42_pd(&mut self) -> RegGpio42PdW<'_, GpioCfg42Spec> {
        RegGpio42PdW::new(self, 5)
    }
}
#[doc = "gpio_cfg42 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg42::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg42::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpioCfg42Spec;
impl crate::RegisterSpec for GpioCfg42Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpio_cfg42::R`](R) reader structure"]
impl crate::Readable for GpioCfg42Spec {}
#[doc = "`write(|w| ..)` method takes [`gpio_cfg42::W`](W) writer structure"]
impl crate::Writable for GpioCfg42Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpio_cfg42 to value 0x02"]
impl crate::Resettable for GpioCfg42Spec {
    const RESET_VALUE: u32 = 0x02;
}
