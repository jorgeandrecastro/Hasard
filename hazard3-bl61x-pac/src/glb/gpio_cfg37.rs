#[doc = "Register `gpio_cfg37` reader"]
pub type R = crate::R<GpioCfg37Spec>;
#[doc = "Register `gpio_cfg37` writer"]
pub type W = crate::W<GpioCfg37Spec>;
#[doc = "Field `reg_gpio_37_ie` reader - "]
pub type RegGpio37IeR = crate::BitReader;
#[doc = "Field `reg_gpio_37_ie` writer - "]
pub type RegGpio37IeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_37_smt` reader - "]
pub type RegGpio37SmtR = crate::BitReader;
#[doc = "Field `reg_gpio_37_smt` writer - "]
pub type RegGpio37SmtW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_37_drv` reader - "]
pub type RegGpio37DrvR = crate::FieldReader;
#[doc = "Field `reg_gpio_37_drv` writer - "]
pub type RegGpio37DrvW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `reg_gpio_37_pu` reader - "]
pub type RegGpio37PuR = crate::BitReader;
#[doc = "Field `reg_gpio_37_pu` writer - "]
pub type RegGpio37PuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_37_pd` reader - "]
pub type RegGpio37PdR = crate::BitReader;
#[doc = "Field `reg_gpio_37_pd` writer - "]
pub type RegGpio37PdW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_37_ie(&self) -> RegGpio37IeR {
        RegGpio37IeR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_37_smt(&self) -> RegGpio37SmtR {
        RegGpio37SmtR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_37_drv(&self) -> RegGpio37DrvR {
        RegGpio37DrvR::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_37_pu(&self) -> RegGpio37PuR {
        RegGpio37PuR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_37_pd(&self) -> RegGpio37PdR {
        RegGpio37PdR::new(((self.bits >> 5) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_37_ie(&mut self) -> RegGpio37IeW<'_, GpioCfg37Spec> {
        RegGpio37IeW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_37_smt(&mut self) -> RegGpio37SmtW<'_, GpioCfg37Spec> {
        RegGpio37SmtW::new(self, 1)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_37_drv(&mut self) -> RegGpio37DrvW<'_, GpioCfg37Spec> {
        RegGpio37DrvW::new(self, 2)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_37_pu(&mut self) -> RegGpio37PuW<'_, GpioCfg37Spec> {
        RegGpio37PuW::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_37_pd(&mut self) -> RegGpio37PdW<'_, GpioCfg37Spec> {
        RegGpio37PdW::new(self, 5)
    }
}
#[doc = "gpio_cfg37 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg37::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg37::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpioCfg37Spec;
impl crate::RegisterSpec for GpioCfg37Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpio_cfg37::R`](R) reader structure"]
impl crate::Readable for GpioCfg37Spec {}
#[doc = "`write(|w| ..)` method takes [`gpio_cfg37::W`](W) writer structure"]
impl crate::Writable for GpioCfg37Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpio_cfg37 to value 0x02"]
impl crate::Resettable for GpioCfg37Spec {
    const RESET_VALUE: u32 = 0x02;
}
