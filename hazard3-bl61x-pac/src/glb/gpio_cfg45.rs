#[doc = "Register `gpio_cfg45` reader"]
pub type R = crate::R<GpioCfg45Spec>;
#[doc = "Register `gpio_cfg45` writer"]
pub type W = crate::W<GpioCfg45Spec>;
#[doc = "Field `reg_gpio_45_ie` reader - "]
pub type RegGpio45IeR = crate::BitReader;
#[doc = "Field `reg_gpio_45_ie` writer - "]
pub type RegGpio45IeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_45_smt` reader - "]
pub type RegGpio45SmtR = crate::BitReader;
#[doc = "Field `reg_gpio_45_smt` writer - "]
pub type RegGpio45SmtW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_45_drv` reader - "]
pub type RegGpio45DrvR = crate::FieldReader;
#[doc = "Field `reg_gpio_45_drv` writer - "]
pub type RegGpio45DrvW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `reg_gpio_45_pu` reader - "]
pub type RegGpio45PuR = crate::BitReader;
#[doc = "Field `reg_gpio_45_pu` writer - "]
pub type RegGpio45PuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_45_pd` reader - "]
pub type RegGpio45PdR = crate::BitReader;
#[doc = "Field `reg_gpio_45_pd` writer - "]
pub type RegGpio45PdW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_45_ie(&self) -> RegGpio45IeR {
        RegGpio45IeR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_45_smt(&self) -> RegGpio45SmtR {
        RegGpio45SmtR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_45_drv(&self) -> RegGpio45DrvR {
        RegGpio45DrvR::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_45_pu(&self) -> RegGpio45PuR {
        RegGpio45PuR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_45_pd(&self) -> RegGpio45PdR {
        RegGpio45PdR::new(((self.bits >> 5) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_45_ie(&mut self) -> RegGpio45IeW<'_, GpioCfg45Spec> {
        RegGpio45IeW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_45_smt(&mut self) -> RegGpio45SmtW<'_, GpioCfg45Spec> {
        RegGpio45SmtW::new(self, 1)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_45_drv(&mut self) -> RegGpio45DrvW<'_, GpioCfg45Spec> {
        RegGpio45DrvW::new(self, 2)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_45_pu(&mut self) -> RegGpio45PuW<'_, GpioCfg45Spec> {
        RegGpio45PuW::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_45_pd(&mut self) -> RegGpio45PdW<'_, GpioCfg45Spec> {
        RegGpio45PdW::new(self, 5)
    }
}
#[doc = "gpio_cfg45 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg45::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg45::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpioCfg45Spec;
impl crate::RegisterSpec for GpioCfg45Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpio_cfg45::R`](R) reader structure"]
impl crate::Readable for GpioCfg45Spec {}
#[doc = "`write(|w| ..)` method takes [`gpio_cfg45::W`](W) writer structure"]
impl crate::Writable for GpioCfg45Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpio_cfg45 to value 0x02"]
impl crate::Resettable for GpioCfg45Spec {
    const RESET_VALUE: u32 = 0x02;
}
