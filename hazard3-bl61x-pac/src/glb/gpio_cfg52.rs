#[doc = "Register `gpio_cfg52` reader"]
pub type R = crate::R<GpioCfg52Spec>;
#[doc = "Register `gpio_cfg52` writer"]
pub type W = crate::W<GpioCfg52Spec>;
#[doc = "Field `reg_gpio_52_ie` reader - "]
pub type RegGpio52IeR = crate::BitReader;
#[doc = "Field `reg_gpio_52_ie` writer - "]
pub type RegGpio52IeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_52_smt` reader - "]
pub type RegGpio52SmtR = crate::BitReader;
#[doc = "Field `reg_gpio_52_smt` writer - "]
pub type RegGpio52SmtW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_52_drv` reader - "]
pub type RegGpio52DrvR = crate::FieldReader;
#[doc = "Field `reg_gpio_52_drv` writer - "]
pub type RegGpio52DrvW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `reg_gpio_52_pu` reader - "]
pub type RegGpio52PuR = crate::BitReader;
#[doc = "Field `reg_gpio_52_pu` writer - "]
pub type RegGpio52PuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_52_pd` reader - "]
pub type RegGpio52PdR = crate::BitReader;
#[doc = "Field `reg_gpio_52_pd` writer - "]
pub type RegGpio52PdW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_52_ie(&self) -> RegGpio52IeR {
        RegGpio52IeR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_52_smt(&self) -> RegGpio52SmtR {
        RegGpio52SmtR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_52_drv(&self) -> RegGpio52DrvR {
        RegGpio52DrvR::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_52_pu(&self) -> RegGpio52PuR {
        RegGpio52PuR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_52_pd(&self) -> RegGpio52PdR {
        RegGpio52PdR::new(((self.bits >> 5) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_52_ie(&mut self) -> RegGpio52IeW<'_, GpioCfg52Spec> {
        RegGpio52IeW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_52_smt(&mut self) -> RegGpio52SmtW<'_, GpioCfg52Spec> {
        RegGpio52SmtW::new(self, 1)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_52_drv(&mut self) -> RegGpio52DrvW<'_, GpioCfg52Spec> {
        RegGpio52DrvW::new(self, 2)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_52_pu(&mut self) -> RegGpio52PuW<'_, GpioCfg52Spec> {
        RegGpio52PuW::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_52_pd(&mut self) -> RegGpio52PdW<'_, GpioCfg52Spec> {
        RegGpio52PdW::new(self, 5)
    }
}
#[doc = "gpio_cfg52 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg52::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg52::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpioCfg52Spec;
impl crate::RegisterSpec for GpioCfg52Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpio_cfg52::R`](R) reader structure"]
impl crate::Readable for GpioCfg52Spec {}
#[doc = "`write(|w| ..)` method takes [`gpio_cfg52::W`](W) writer structure"]
impl crate::Writable for GpioCfg52Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpio_cfg52 to value 0x02"]
impl crate::Resettable for GpioCfg52Spec {
    const RESET_VALUE: u32 = 0x02;
}
