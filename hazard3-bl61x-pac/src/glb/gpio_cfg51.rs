#[doc = "Register `gpio_cfg51` reader"]
pub type R = crate::R<GpioCfg51Spec>;
#[doc = "Register `gpio_cfg51` writer"]
pub type W = crate::W<GpioCfg51Spec>;
#[doc = "Field `reg_gpio_51_ie` reader - "]
pub type RegGpio51IeR = crate::BitReader;
#[doc = "Field `reg_gpio_51_ie` writer - "]
pub type RegGpio51IeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_51_smt` reader - "]
pub type RegGpio51SmtR = crate::BitReader;
#[doc = "Field `reg_gpio_51_smt` writer - "]
pub type RegGpio51SmtW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_51_drv` reader - "]
pub type RegGpio51DrvR = crate::FieldReader;
#[doc = "Field `reg_gpio_51_drv` writer - "]
pub type RegGpio51DrvW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `reg_gpio_51_pu` reader - "]
pub type RegGpio51PuR = crate::BitReader;
#[doc = "Field `reg_gpio_51_pu` writer - "]
pub type RegGpio51PuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_51_pd` reader - "]
pub type RegGpio51PdR = crate::BitReader;
#[doc = "Field `reg_gpio_51_pd` writer - "]
pub type RegGpio51PdW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_51_ie(&self) -> RegGpio51IeR {
        RegGpio51IeR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_51_smt(&self) -> RegGpio51SmtR {
        RegGpio51SmtR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_51_drv(&self) -> RegGpio51DrvR {
        RegGpio51DrvR::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_51_pu(&self) -> RegGpio51PuR {
        RegGpio51PuR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_51_pd(&self) -> RegGpio51PdR {
        RegGpio51PdR::new(((self.bits >> 5) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_51_ie(&mut self) -> RegGpio51IeW<'_, GpioCfg51Spec> {
        RegGpio51IeW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_51_smt(&mut self) -> RegGpio51SmtW<'_, GpioCfg51Spec> {
        RegGpio51SmtW::new(self, 1)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_51_drv(&mut self) -> RegGpio51DrvW<'_, GpioCfg51Spec> {
        RegGpio51DrvW::new(self, 2)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_51_pu(&mut self) -> RegGpio51PuW<'_, GpioCfg51Spec> {
        RegGpio51PuW::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_51_pd(&mut self) -> RegGpio51PdW<'_, GpioCfg51Spec> {
        RegGpio51PdW::new(self, 5)
    }
}
#[doc = "gpio_cfg51 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg51::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg51::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpioCfg51Spec;
impl crate::RegisterSpec for GpioCfg51Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpio_cfg51::R`](R) reader structure"]
impl crate::Readable for GpioCfg51Spec {}
#[doc = "`write(|w| ..)` method takes [`gpio_cfg51::W`](W) writer structure"]
impl crate::Writable for GpioCfg51Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpio_cfg51 to value 0x02"]
impl crate::Resettable for GpioCfg51Spec {
    const RESET_VALUE: u32 = 0x02;
}
