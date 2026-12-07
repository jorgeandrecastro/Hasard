#[doc = "Register `gpio_cfg40` reader"]
pub type R = crate::R<GpioCfg40Spec>;
#[doc = "Register `gpio_cfg40` writer"]
pub type W = crate::W<GpioCfg40Spec>;
#[doc = "Field `reg_gpio_40_ie` reader - "]
pub type RegGpio40IeR = crate::BitReader;
#[doc = "Field `reg_gpio_40_ie` writer - "]
pub type RegGpio40IeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_40_smt` reader - "]
pub type RegGpio40SmtR = crate::BitReader;
#[doc = "Field `reg_gpio_40_smt` writer - "]
pub type RegGpio40SmtW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_40_drv` reader - "]
pub type RegGpio40DrvR = crate::FieldReader;
#[doc = "Field `reg_gpio_40_drv` writer - "]
pub type RegGpio40DrvW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `reg_gpio_40_pu` reader - "]
pub type RegGpio40PuR = crate::BitReader;
#[doc = "Field `reg_gpio_40_pu` writer - "]
pub type RegGpio40PuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_40_pd` reader - "]
pub type RegGpio40PdR = crate::BitReader;
#[doc = "Field `reg_gpio_40_pd` writer - "]
pub type RegGpio40PdW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_40_ie(&self) -> RegGpio40IeR {
        RegGpio40IeR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_40_smt(&self) -> RegGpio40SmtR {
        RegGpio40SmtR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_40_drv(&self) -> RegGpio40DrvR {
        RegGpio40DrvR::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_40_pu(&self) -> RegGpio40PuR {
        RegGpio40PuR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_40_pd(&self) -> RegGpio40PdR {
        RegGpio40PdR::new(((self.bits >> 5) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_40_ie(&mut self) -> RegGpio40IeW<'_, GpioCfg40Spec> {
        RegGpio40IeW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_40_smt(&mut self) -> RegGpio40SmtW<'_, GpioCfg40Spec> {
        RegGpio40SmtW::new(self, 1)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_40_drv(&mut self) -> RegGpio40DrvW<'_, GpioCfg40Spec> {
        RegGpio40DrvW::new(self, 2)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_40_pu(&mut self) -> RegGpio40PuW<'_, GpioCfg40Spec> {
        RegGpio40PuW::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_40_pd(&mut self) -> RegGpio40PdW<'_, GpioCfg40Spec> {
        RegGpio40PdW::new(self, 5)
    }
}
#[doc = "gpio_cfg40 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg40::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg40::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpioCfg40Spec;
impl crate::RegisterSpec for GpioCfg40Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpio_cfg40::R`](R) reader structure"]
impl crate::Readable for GpioCfg40Spec {}
#[doc = "`write(|w| ..)` method takes [`gpio_cfg40::W`](W) writer structure"]
impl crate::Writable for GpioCfg40Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpio_cfg40 to value 0x02"]
impl crate::Resettable for GpioCfg40Spec {
    const RESET_VALUE: u32 = 0x02;
}
