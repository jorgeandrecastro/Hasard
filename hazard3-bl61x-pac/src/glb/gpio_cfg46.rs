#[doc = "Register `gpio_cfg46` reader"]
pub type R = crate::R<GpioCfg46Spec>;
#[doc = "Register `gpio_cfg46` writer"]
pub type W = crate::W<GpioCfg46Spec>;
#[doc = "Field `reg_gpio_46_ie` reader - "]
pub type RegGpio46IeR = crate::BitReader;
#[doc = "Field `reg_gpio_46_ie` writer - "]
pub type RegGpio46IeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_46_smt` reader - "]
pub type RegGpio46SmtR = crate::BitReader;
#[doc = "Field `reg_gpio_46_smt` writer - "]
pub type RegGpio46SmtW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_46_drv` reader - "]
pub type RegGpio46DrvR = crate::FieldReader;
#[doc = "Field `reg_gpio_46_drv` writer - "]
pub type RegGpio46DrvW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `reg_gpio_46_pu` reader - "]
pub type RegGpio46PuR = crate::BitReader;
#[doc = "Field `reg_gpio_46_pu` writer - "]
pub type RegGpio46PuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_46_pd` reader - "]
pub type RegGpio46PdR = crate::BitReader;
#[doc = "Field `reg_gpio_46_pd` writer - "]
pub type RegGpio46PdW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_46_ie(&self) -> RegGpio46IeR {
        RegGpio46IeR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_46_smt(&self) -> RegGpio46SmtR {
        RegGpio46SmtR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_46_drv(&self) -> RegGpio46DrvR {
        RegGpio46DrvR::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_46_pu(&self) -> RegGpio46PuR {
        RegGpio46PuR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_46_pd(&self) -> RegGpio46PdR {
        RegGpio46PdR::new(((self.bits >> 5) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_46_ie(&mut self) -> RegGpio46IeW<'_, GpioCfg46Spec> {
        RegGpio46IeW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_46_smt(&mut self) -> RegGpio46SmtW<'_, GpioCfg46Spec> {
        RegGpio46SmtW::new(self, 1)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_46_drv(&mut self) -> RegGpio46DrvW<'_, GpioCfg46Spec> {
        RegGpio46DrvW::new(self, 2)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_46_pu(&mut self) -> RegGpio46PuW<'_, GpioCfg46Spec> {
        RegGpio46PuW::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_46_pd(&mut self) -> RegGpio46PdW<'_, GpioCfg46Spec> {
        RegGpio46PdW::new(self, 5)
    }
}
#[doc = "gpio_cfg46 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg46::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg46::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpioCfg46Spec;
impl crate::RegisterSpec for GpioCfg46Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpio_cfg46::R`](R) reader structure"]
impl crate::Readable for GpioCfg46Spec {}
#[doc = "`write(|w| ..)` method takes [`gpio_cfg46::W`](W) writer structure"]
impl crate::Writable for GpioCfg46Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpio_cfg46 to value 0x02"]
impl crate::Resettable for GpioCfg46Spec {
    const RESET_VALUE: u32 = 0x02;
}
