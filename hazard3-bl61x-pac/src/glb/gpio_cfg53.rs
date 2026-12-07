#[doc = "Register `gpio_cfg53` reader"]
pub type R = crate::R<GpioCfg53Spec>;
#[doc = "Register `gpio_cfg53` writer"]
pub type W = crate::W<GpioCfg53Spec>;
#[doc = "Field `reg_gpio_53_ie` reader - "]
pub type RegGpio53IeR = crate::BitReader;
#[doc = "Field `reg_gpio_53_ie` writer - "]
pub type RegGpio53IeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_53_smt` reader - "]
pub type RegGpio53SmtR = crate::BitReader;
#[doc = "Field `reg_gpio_53_smt` writer - "]
pub type RegGpio53SmtW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_53_drv` reader - "]
pub type RegGpio53DrvR = crate::FieldReader;
#[doc = "Field `reg_gpio_53_drv` writer - "]
pub type RegGpio53DrvW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `reg_gpio_53_pu` reader - "]
pub type RegGpio53PuR = crate::BitReader;
#[doc = "Field `reg_gpio_53_pu` writer - "]
pub type RegGpio53PuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_53_pd` reader - "]
pub type RegGpio53PdR = crate::BitReader;
#[doc = "Field `reg_gpio_53_pd` writer - "]
pub type RegGpio53PdW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_53_ie(&self) -> RegGpio53IeR {
        RegGpio53IeR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_53_smt(&self) -> RegGpio53SmtR {
        RegGpio53SmtR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_53_drv(&self) -> RegGpio53DrvR {
        RegGpio53DrvR::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_53_pu(&self) -> RegGpio53PuR {
        RegGpio53PuR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_53_pd(&self) -> RegGpio53PdR {
        RegGpio53PdR::new(((self.bits >> 5) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_53_ie(&mut self) -> RegGpio53IeW<'_, GpioCfg53Spec> {
        RegGpio53IeW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_53_smt(&mut self) -> RegGpio53SmtW<'_, GpioCfg53Spec> {
        RegGpio53SmtW::new(self, 1)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_53_drv(&mut self) -> RegGpio53DrvW<'_, GpioCfg53Spec> {
        RegGpio53DrvW::new(self, 2)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_53_pu(&mut self) -> RegGpio53PuW<'_, GpioCfg53Spec> {
        RegGpio53PuW::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_53_pd(&mut self) -> RegGpio53PdW<'_, GpioCfg53Spec> {
        RegGpio53PdW::new(self, 5)
    }
}
#[doc = "gpio_cfg53 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg53::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg53::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpioCfg53Spec;
impl crate::RegisterSpec for GpioCfg53Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpio_cfg53::R`](R) reader structure"]
impl crate::Readable for GpioCfg53Spec {}
#[doc = "`write(|w| ..)` method takes [`gpio_cfg53::W`](W) writer structure"]
impl crate::Writable for GpioCfg53Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpio_cfg53 to value 0x02"]
impl crate::Resettable for GpioCfg53Spec {
    const RESET_VALUE: u32 = 0x02;
}
