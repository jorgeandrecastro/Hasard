#[doc = "Register `gpio_cfg39` reader"]
pub type R = crate::R<GpioCfg39Spec>;
#[doc = "Register `gpio_cfg39` writer"]
pub type W = crate::W<GpioCfg39Spec>;
#[doc = "Field `reg_gpio_39_ie` reader - "]
pub type RegGpio39IeR = crate::BitReader;
#[doc = "Field `reg_gpio_39_ie` writer - "]
pub type RegGpio39IeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_39_smt` reader - "]
pub type RegGpio39SmtR = crate::BitReader;
#[doc = "Field `reg_gpio_39_smt` writer - "]
pub type RegGpio39SmtW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_39_drv` reader - "]
pub type RegGpio39DrvR = crate::FieldReader;
#[doc = "Field `reg_gpio_39_drv` writer - "]
pub type RegGpio39DrvW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `reg_gpio_39_pu` reader - "]
pub type RegGpio39PuR = crate::BitReader;
#[doc = "Field `reg_gpio_39_pu` writer - "]
pub type RegGpio39PuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_39_pd` reader - "]
pub type RegGpio39PdR = crate::BitReader;
#[doc = "Field `reg_gpio_39_pd` writer - "]
pub type RegGpio39PdW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_39_ie(&self) -> RegGpio39IeR {
        RegGpio39IeR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_39_smt(&self) -> RegGpio39SmtR {
        RegGpio39SmtR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_39_drv(&self) -> RegGpio39DrvR {
        RegGpio39DrvR::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_39_pu(&self) -> RegGpio39PuR {
        RegGpio39PuR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_39_pd(&self) -> RegGpio39PdR {
        RegGpio39PdR::new(((self.bits >> 5) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_39_ie(&mut self) -> RegGpio39IeW<'_, GpioCfg39Spec> {
        RegGpio39IeW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_39_smt(&mut self) -> RegGpio39SmtW<'_, GpioCfg39Spec> {
        RegGpio39SmtW::new(self, 1)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_39_drv(&mut self) -> RegGpio39DrvW<'_, GpioCfg39Spec> {
        RegGpio39DrvW::new(self, 2)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_39_pu(&mut self) -> RegGpio39PuW<'_, GpioCfg39Spec> {
        RegGpio39PuW::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_39_pd(&mut self) -> RegGpio39PdW<'_, GpioCfg39Spec> {
        RegGpio39PdW::new(self, 5)
    }
}
#[doc = "gpio_cfg39 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg39::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg39::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpioCfg39Spec;
impl crate::RegisterSpec for GpioCfg39Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpio_cfg39::R`](R) reader structure"]
impl crate::Readable for GpioCfg39Spec {}
#[doc = "`write(|w| ..)` method takes [`gpio_cfg39::W`](W) writer structure"]
impl crate::Writable for GpioCfg39Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpio_cfg39 to value 0x02"]
impl crate::Resettable for GpioCfg39Spec {
    const RESET_VALUE: u32 = 0x02;
}
