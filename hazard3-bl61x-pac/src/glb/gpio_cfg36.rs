#[doc = "Register `gpio_cfg36` reader"]
pub type R = crate::R<GpioCfg36Spec>;
#[doc = "Register `gpio_cfg36` writer"]
pub type W = crate::W<GpioCfg36Spec>;
#[doc = "Field `reg_gpio_36_ie` reader - "]
pub type RegGpio36IeR = crate::BitReader;
#[doc = "Field `reg_gpio_36_ie` writer - "]
pub type RegGpio36IeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_36_smt` reader - "]
pub type RegGpio36SmtR = crate::BitReader;
#[doc = "Field `reg_gpio_36_smt` writer - "]
pub type RegGpio36SmtW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_36_drv` reader - "]
pub type RegGpio36DrvR = crate::FieldReader;
#[doc = "Field `reg_gpio_36_drv` writer - "]
pub type RegGpio36DrvW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `reg_gpio_36_pu` reader - "]
pub type RegGpio36PuR = crate::BitReader;
#[doc = "Field `reg_gpio_36_pu` writer - "]
pub type RegGpio36PuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_36_pd` reader - "]
pub type RegGpio36PdR = crate::BitReader;
#[doc = "Field `reg_gpio_36_pd` writer - "]
pub type RegGpio36PdW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_36_ie(&self) -> RegGpio36IeR {
        RegGpio36IeR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_36_smt(&self) -> RegGpio36SmtR {
        RegGpio36SmtR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_36_drv(&self) -> RegGpio36DrvR {
        RegGpio36DrvR::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_36_pu(&self) -> RegGpio36PuR {
        RegGpio36PuR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_36_pd(&self) -> RegGpio36PdR {
        RegGpio36PdR::new(((self.bits >> 5) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_36_ie(&mut self) -> RegGpio36IeW<'_, GpioCfg36Spec> {
        RegGpio36IeW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_36_smt(&mut self) -> RegGpio36SmtW<'_, GpioCfg36Spec> {
        RegGpio36SmtW::new(self, 1)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_36_drv(&mut self) -> RegGpio36DrvW<'_, GpioCfg36Spec> {
        RegGpio36DrvW::new(self, 2)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_36_pu(&mut self) -> RegGpio36PuW<'_, GpioCfg36Spec> {
        RegGpio36PuW::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_36_pd(&mut self) -> RegGpio36PdW<'_, GpioCfg36Spec> {
        RegGpio36PdW::new(self, 5)
    }
}
#[doc = "gpio_cfg36 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg36::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg36::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpioCfg36Spec;
impl crate::RegisterSpec for GpioCfg36Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpio_cfg36::R`](R) reader structure"]
impl crate::Readable for GpioCfg36Spec {}
#[doc = "`write(|w| ..)` method takes [`gpio_cfg36::W`](W) writer structure"]
impl crate::Writable for GpioCfg36Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpio_cfg36 to value 0x02"]
impl crate::Resettable for GpioCfg36Spec {
    const RESET_VALUE: u32 = 0x02;
}
