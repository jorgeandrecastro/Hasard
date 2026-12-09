#[doc = "Register `gpio_cfg54` reader"]
pub type R = crate::R<GpioCfg54Spec>;
#[doc = "Register `gpio_cfg54` writer"]
pub type W = crate::W<GpioCfg54Spec>;
#[doc = "Field `reg_gpio_54_ie` reader - "]
pub type RegGpio54IeR = crate::BitReader;
#[doc = "Field `reg_gpio_54_ie` writer - "]
pub type RegGpio54IeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_54_smt` reader - "]
pub type RegGpio54SmtR = crate::BitReader;
#[doc = "Field `reg_gpio_54_smt` writer - "]
pub type RegGpio54SmtW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_54_drv` reader - "]
pub type RegGpio54DrvR = crate::FieldReader;
#[doc = "Field `reg_gpio_54_drv` writer - "]
pub type RegGpio54DrvW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `reg_gpio_54_pu` reader - "]
pub type RegGpio54PuR = crate::BitReader;
#[doc = "Field `reg_gpio_54_pu` writer - "]
pub type RegGpio54PuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_54_pd` reader - "]
pub type RegGpio54PdR = crate::BitReader;
#[doc = "Field `reg_gpio_54_pd` writer - "]
pub type RegGpio54PdW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_54_ie(&self) -> RegGpio54IeR {
        RegGpio54IeR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_54_smt(&self) -> RegGpio54SmtR {
        RegGpio54SmtR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_54_drv(&self) -> RegGpio54DrvR {
        RegGpio54DrvR::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_54_pu(&self) -> RegGpio54PuR {
        RegGpio54PuR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_54_pd(&self) -> RegGpio54PdR {
        RegGpio54PdR::new(((self.bits >> 5) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_54_ie(&mut self) -> RegGpio54IeW<'_, GpioCfg54Spec> {
        RegGpio54IeW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_54_smt(&mut self) -> RegGpio54SmtW<'_, GpioCfg54Spec> {
        RegGpio54SmtW::new(self, 1)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_54_drv(&mut self) -> RegGpio54DrvW<'_, GpioCfg54Spec> {
        RegGpio54DrvW::new(self, 2)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_54_pu(&mut self) -> RegGpio54PuW<'_, GpioCfg54Spec> {
        RegGpio54PuW::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_54_pd(&mut self) -> RegGpio54PdW<'_, GpioCfg54Spec> {
        RegGpio54PdW::new(self, 5)
    }
}
#[doc = "gpio_cfg54 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg54::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg54::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpioCfg54Spec;
impl crate::RegisterSpec for GpioCfg54Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpio_cfg54::R`](R) reader structure"]
impl crate::Readable for GpioCfg54Spec {}
#[doc = "`write(|w| ..)` method takes [`gpio_cfg54::W`](W) writer structure"]
impl crate::Writable for GpioCfg54Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpio_cfg54 to value 0x02"]
impl crate::Resettable for GpioCfg54Spec {
    const RESET_VALUE: u32 = 0x02;
}
