#[doc = "Register `gpio_cfg50` reader"]
pub type R = crate::R<GpioCfg50Spec>;
#[doc = "Register `gpio_cfg50` writer"]
pub type W = crate::W<GpioCfg50Spec>;
#[doc = "Field `reg_gpio_50_ie` reader - "]
pub type RegGpio50IeR = crate::BitReader;
#[doc = "Field `reg_gpio_50_ie` writer - "]
pub type RegGpio50IeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_50_smt` reader - "]
pub type RegGpio50SmtR = crate::BitReader;
#[doc = "Field `reg_gpio_50_smt` writer - "]
pub type RegGpio50SmtW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_50_drv` reader - "]
pub type RegGpio50DrvR = crate::FieldReader;
#[doc = "Field `reg_gpio_50_drv` writer - "]
pub type RegGpio50DrvW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `reg_gpio_50_pu` reader - "]
pub type RegGpio50PuR = crate::BitReader;
#[doc = "Field `reg_gpio_50_pu` writer - "]
pub type RegGpio50PuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_50_pd` reader - "]
pub type RegGpio50PdR = crate::BitReader;
#[doc = "Field `reg_gpio_50_pd` writer - "]
pub type RegGpio50PdW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_50_ie(&self) -> RegGpio50IeR {
        RegGpio50IeR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_50_smt(&self) -> RegGpio50SmtR {
        RegGpio50SmtR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_50_drv(&self) -> RegGpio50DrvR {
        RegGpio50DrvR::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_50_pu(&self) -> RegGpio50PuR {
        RegGpio50PuR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_50_pd(&self) -> RegGpio50PdR {
        RegGpio50PdR::new(((self.bits >> 5) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_50_ie(&mut self) -> RegGpio50IeW<'_, GpioCfg50Spec> {
        RegGpio50IeW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_50_smt(&mut self) -> RegGpio50SmtW<'_, GpioCfg50Spec> {
        RegGpio50SmtW::new(self, 1)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_50_drv(&mut self) -> RegGpio50DrvW<'_, GpioCfg50Spec> {
        RegGpio50DrvW::new(self, 2)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_50_pu(&mut self) -> RegGpio50PuW<'_, GpioCfg50Spec> {
        RegGpio50PuW::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_50_pd(&mut self) -> RegGpio50PdW<'_, GpioCfg50Spec> {
        RegGpio50PdW::new(self, 5)
    }
}
#[doc = "gpio_cfg50 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg50::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg50::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpioCfg50Spec;
impl crate::RegisterSpec for GpioCfg50Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpio_cfg50::R`](R) reader structure"]
impl crate::Readable for GpioCfg50Spec {}
#[doc = "`write(|w| ..)` method takes [`gpio_cfg50::W`](W) writer structure"]
impl crate::Writable for GpioCfg50Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpio_cfg50 to value 0x02"]
impl crate::Resettable for GpioCfg50Spec {
    const RESET_VALUE: u32 = 0x02;
}
